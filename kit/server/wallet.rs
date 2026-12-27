//! What a player owns, as a book that only grows: every coin has an entry, and every message has a key.
//! Rules only, without clock, network or database. Guide: wallet. The same in SQL: kit/server/wallet.sql.
//!
//! Every act can arrive twice: a double click, a retry after a lost line, a payment message sent three times.
//! The same key with the same content changes nothing the second time; with other content it is refused.

use std::{collections::HashMap, fmt};

/// Bought and given gems stay apart: refunds and the books of the company need to know which is which.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Purse {
    Paid,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Purchase,
    AdReward,
    Quest,
    Spend,
    Refund,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub player: String,
    pub purse: Purse,
    /// Whole gems: in is above zero, out is below.
    pub amount: i64,
    pub reason: Reason,
    /// The order, the quest or the thing it was for.
    pub reference: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderState {
    Open,
    Paid,
    Refunded,
}

/// What the server agreed to, before any money moved. The price is the server's, never the client's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub player: String,
    pub price: i64,
    pub gems: i64,
    pub state: OrderState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Done {
    Now,
    /// The same act had arrived before. Answer as if it were new.
    Before,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotEnough,
    /// After a refund the paid gems are below zero: nothing can be bought until that is made good.
    Owes,
    /// One key, two different acts: a bug or an attack. Tell a person.
    KeyUsed,
    NoSuchOrder,
    WrongAmount,
    AlreadyOwned,
    BadAmount,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotEnough => "not enough gems",
            Self::Owes => "a refund has to be made good first",
            Self::KeyUsed => "this key belongs to another act",
            Self::NoSuchOrder => "there is no such order",
            Self::WrongAmount => "the amount is not the price of the order",
            Self::AlreadyOwned => "already owned",
            Self::BadAmount => "an amount has to be above zero",
        })
    }
}

#[derive(Default)]
pub struct Wallet {
    entries: Vec<Entry>,
    /// Always the sum of the entries; `audit` compares.
    balances: HashMap<(String, Purse), i64>,
    orders: HashMap<String, Order>,
    owned: HashMap<String, Vec<String>>,
    /// Key of an act → what it asked for.
    keys: HashMap<String, String>,
}

impl Wallet {
    pub fn balance(&self, player: &str, purse: Purse) -> i64 {
        let key = (player.to_owned(), purse);
        self.balances.get(&key).copied().unwrap_or(0)
    }

    pub fn owned(&self, player: &str) -> &[String] {
        self.owned.get(player).map_or(&[], Vec::as_slice)
    }

    pub fn entries<'a>(&'a self, player: &'a str) -> impl DoubleEndedIterator<Item = &'a Entry> {
        self.entries.iter().filter(move |it| it.player == player)
    }

    pub fn order(&self, id: &str) -> Option<&Order> {
        self.orders.get(id)
    }

    /// Gems for a quest or an advertisement. `key`: the number of the quest or of the view, given by the
    /// server or by the ad network, never made up by the client.
    pub fn give(
        &mut self,
        player: &str,
        gems: i64,
        reason: Reason,
        key: &str,
    ) -> Result<Done, Refusal> {
        if gems <= 0 {
            return Err(Refusal::BadAmount);
        }
        let act = format!("give {player} {gems} {reason:?}");
        if self.came_before(&format!("give:{key}"), &act)? {
            return Ok(Done::Before);
        }
        self.write(player, Purse::Free, gems, reason, key);
        Ok(Done::Now)
    }

    /// The player wants to pay: write down for what, before the payment page opens.
    pub fn open(&mut self, id: &str, player: &str, price: i64, gems: i64) -> Result<Done, Refusal> {
        if price <= 0 || gems <= 0 {
            return Err(Refusal::BadAmount);
        }
        let act = format!("open {player} {price} {gems}");
        if self.came_before(&format!("order:{id}"), &act)? {
            return Ok(Done::Before);
        }
        let order = Order {
            player: player.to_owned(),
            price,
            gems,
            state: OrderState::Open,
        };
        self.orders.insert(id.to_owned(), order);
        Ok(Done::Now)
    }

    /// The payment provider says that `amount` was paid. Call it only after its signature was checked.
    pub fn paid(&mut self, id: &str, amount: i64) -> Result<Done, Refusal> {
        let order = self.orders.get_mut(id).ok_or(Refusal::NoSuchOrder)?;
        if amount != order.price {
            return Err(Refusal::WrongAmount);
        }
        // Refunded already: messages overtake each other. The money is back, so nothing is given.
        if order.state != OrderState::Open {
            return Ok(Done::Before);
        }
        order.state = OrderState::Paid;
        let (player, gems) = (order.player.clone(), order.gems);
        self.write(&player, Purse::Paid, gems, Reason::Purchase, id);
        Ok(Done::Now)
    }

    /// The money went back. What was already spent leaves the paid gems below zero.
    pub fn refunded(&mut self, id: &str) -> Result<Done, Refusal> {
        let order = self.orders.get_mut(id).ok_or(Refusal::NoSuchOrder)?;
        let before = order.state;
        order.state = OrderState::Refunded;
        let (player, gems) = (order.player.clone(), order.gems);
        match before {
            OrderState::Refunded => return Ok(Done::Before),
            OrderState::Open => {}
            OrderState::Paid => self.write(&player, Purse::Paid, -gems, Reason::Refund, id),
        }
        Ok(Done::Now)
    }

    /// One thing for gems, given ones first. The price comes from the server's table. `key` is made once for
    /// each wish of the player and kept until an answer arrives.
    pub fn buy(
        &mut self,
        player: &str,
        thing: &str,
        price: i64,
        key: &str,
    ) -> Result<Done, Refusal> {
        if price <= 0 {
            return Err(Refusal::BadAmount);
        }
        // Not the price: it may have changed between the first try and the second.
        let (key, act) = (format!("buy:{player}:{key}"), format!("buy {thing}"));
        match self.keys.get(&key) {
            Some(before) if *before == act => return Ok(Done::Before),
            Some(_) => return Err(Refusal::KeyUsed),
            None => {}
        }
        let [free, paid] = [Purse::Free, Purse::Paid].map(|it| self.balance(player, it));
        if self.owned(player).iter().any(|it| it == thing) {
            return Err(Refusal::AlreadyOwned);
        }
        if paid < 0 {
            return Err(Refusal::Owes);
        }
        if free + paid < price {
            return Err(Refusal::NotEnough);
        }
        // Only a purchase that went through uses up its key: after "not enough" the player may try again.
        self.keys.insert(key, act);
        let from_free = free.min(price);
        for (purse, amount) in [(Purse::Free, from_free), (Purse::Paid, price - from_free)] {
            if amount > 0 {
                self.write(player, purse, -amount, Reason::Spend, thing);
            }
        }
        let owned = self.owned.entry(player.to_owned()).or_default();
        owned.push(thing.to_owned());
        Ok(Done::Now)
    }

    /// Every balance is the sum of its entries. Run it each night; a difference is an alarm.
    pub fn audit(&self) -> bool {
        let mut sums: HashMap<(String, Purse), i64> = HashMap::new();
        for it in &self.entries {
            *sums.entry((it.player.clone(), it.purse)).or_default() += it.amount;
        }
        sums == self.balances
    }

    fn came_before(&mut self, key: &str, act: &str) -> Result<bool, Refusal> {
        match self.keys.get(key) {
            Some(before) if before == act => Ok(true),
            Some(_) => Err(Refusal::KeyUsed),
            None => {
                self.keys.insert(key.to_owned(), act.to_owned());
                Ok(false)
            }
        }
    }

    fn write(&mut self, player: &str, purse: Purse, amount: i64, reason: Reason, reference: &str) {
        *self.balances.entry((player.to_owned(), purse)).or_default() += amount;
        self.entries.push(Entry {
            player: player.to_owned(),
            purse,
            amount,
            reason,
            reference: reference.to_owned(),
        });
    }
}
