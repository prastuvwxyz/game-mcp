# A wallet that survives double clicks, lost lines and refunds

Code: `kit/server/wallet.rs` (the rules, plain Rust, no libraries) and `kit/server/wallet.sql` (tables for PostgreSQL). `examples/wallet` is a page with a small server: `cargo run --example wallet`.

## Rules

1. **The server decides.** The page says what it wants, never what it costs or what it owns.
2. **A book that only grows.** Each line: player, purse, amount in whole coins, reason, what for. A mistake gets a new line; no line is changed or deleted. The balance is the sum, kept beside it, compared each night.
3. **Every act has a key**, made once for each wish and kept until an answer came, also through a reload. The same key and content again: answer as the first time, change nothing. The same key with other content: refuse, and tell a person.
4. **Bought and given gems apart.** Refunds, taxes and rules for children need to know. Spend given ones first, and write that down for the player.
5. **Take and give in one transaction.** Lock the balance, look for the key, decide, write lines, balance and thing, commit.

An answer, a refusal and no answer are three things. Only after "no answer" does the page ask again, with the same key.

## Buying with real money

1. The server writes down an order: player, product, price. Only then the payment page opens.
2. The proof goes to the server: a receipt from the app, or a message from the bank. Write it down as it came.
3. Check it with the provider, then compare product, amount, currency, app and environment (test or live).
4. In one transaction: order is paid, gems are given. One receipt pays one order, for whoever sends it.
5. Tell the store that it was delivered. Google gives the money back when that does not happen within three days.
6. A job asks again about orders without an answer. Messages get lost.

| Provider | How to know it is real | What is unique | Money back |
|---|---|---|---|
| Google Play | ask the Developer API; not while `PENDING` | `purchaseToken`, not the order id | Voided Purchases API, and a notification |
| App Store | the signed transaction, with Apple's server library | transaction id | notification `REFUND` |
| Steam | `FinalizeTxn` from your server | your own order id | its report |
| Midtrans | SHA-512 of order, status, amount and key | order id and status | a status message |
| Xendit | the `x-callback-token` header | payment id | a message |
| Stripe | signature over the raw body | event id and object id | refund and dispute events |
| Rewarded ad (AdMob) | signed callback to your server | `transaction_id` | |

(From the documentation of each, December 2026. Read it again: names change.)

## Money back

The same amount goes out of the bought gems, with reason refund. Already spent: the balance is below zero, and nothing can be bought until it is made good. Do not take the thing away without a word, and do not ban for one refund. A refund may arrive before its payment: then the late payment gives nothing.

## Alone, without a server

A game on one device can always be cheated by its owner. Accept that; do not sell strength against others. Let the store remember what was bought (`queryPurchases`, `Transaction.currentEntitlements`), and offer "restore purchases".

## Test it

```
game-mcp play http://localhost:8088/ --server "./target/debug/examples/wallet" \
  until:scene=shop click:Chest until:scene=bank click:Pay until:paid=500 click:Scarf click:Scarf until:owned.length=1 expect:paid=440 \
  net:offline click:Star+hat wait:500 net:online until:owned.length=2 expect:paid=320
```

| Do | Must be |
|---|---|
| the same proof twice, and twenty at one moment | given once |
| messages in the wrong order: refund, then paid | nothing given |
| a false signature, another amount, another player's receipt | refused, and written down |
| the server killed after the payment | the gems are there after `restart` |
| the line lost while buying (`net:offline`), then a reload | bought once |
| the sum of the lines | equals the balance, for every test player |
