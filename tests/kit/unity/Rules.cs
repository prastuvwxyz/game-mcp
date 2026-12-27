using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.Json;
using Kit;

// Plays the inputs that tests/kit/web/rules.js wrote, with the C# rules, and prints what happened, line by line.
var all = JsonSerializer.Deserialize<All>(File.ReadAllText(args[0]), new JsonSerializerOptions { IncludeFields = true, PropertyNameCaseInsensitive = true });
string Text(double n) => n.ToString("R", CultureInfo.InvariantCulture);
string Short(double n) { string text = n.ToString("F6", CultureInfo.InvariantCulture); return text == "-0.000000" ? "0.000000" : text; }
int Bit(bool it) => it ? 1 : 0;

var slopes = new Dictionary<char, Tile> { [' '] = Tile.Air, ['#'] = Tile.Wall, ['-'] = Tile.OneWay, ['/'] = Tile.Slope(0, 1), ['\\'] = Tile.Slope(1, 0), ['a'] = Tile.Slope(0, 0.5), ['b'] = Tile.Slope(0.5, 1), ['c'] = Tile.Slope(1, 0.5), ['d'] = Tile.Slope(0.5, 0) };
var hero = new Platformer { DashSpeed = 14, DashTime = 0.15, DashWait = 0.2 };
foreach (Room room in all.Walk.Input)
{
    Tile At(int x, int y) => y < 0 || y > 8 || x < 0 || x > 13 ? Tile.Wall : slopes[room.Rows[8 - y][x]];
    var body = new Body { X = 6.2, Y = 4 };
    foreach (Keys keys in room.Keys)
    {
        Hit hit = hero.Step(body, keys, 1.0 / 60, At);
        Console.WriteLine($"{Short(body.X)} {Short(body.Y)} {Short(body.Vx)} {Short(body.Vy)} {Bit(body.Ground)} {Bit(hit.Left)} {Bit(hit.Right)} {Bit(hit.Up)} {Bit(hit.Jumped)} {Bit(hit.Dashed)}");
    }
}

var (me, effects, quest) = (new int[1], new Effects<int[]>(), new[] { ("wolf", 3), ("home", 1), ("wolf", 1) });
var (level, xp, step, count, done) = (1, 0.0, 0, 0, false);
foreach (Turn now in all.Hero.Input)
{
    double strong = Rpg.Stat(now.Base, now.Changes);
    (level, xp) = Rpg.Gain(level, xp, now.Xp);
    if (now.Effect != "") effects.Add(now.Effect, now.Left, now.Every, it => it[0] += now.Effect == "heal" ? 2 : -1);
    effects.Update(me, now.Dt);
    (step, count, done) = Rpg.Advance(quest, step, count, now.Event);
    Console.WriteLine($"{Text(strong)} {Text(Rpg.Damage(strong, now.Armour))} {Text(Rpg.Needed(level))} {level} {Text(xp)} {me[0]} {string.Join(" ", new[] { "fire", "ice", "heal" }.Select(id => Bit(effects.Has(id))))} {step} {count} {Bit(done)}");
    if (done) (step, count) = (0, 0);
}

var store = new Dictionary<string, string>();
string Get(string key) => store.TryGetValue(key, out string text) ? text : "";
void Set(string key, string text) => store[key] = text;
var first = new Saves(Get, Set, "hero", 1);
var second = new Saves(Get, Set, "hero", 2, new Dictionary<int, Func<string, string>> { [1] = old => old + "+" });
void Look(Saves it) => Console.WriteLine(it.Load() ?? "nothing");
void Cut() => store["hero"] = store["hero"].Substring(0, store["hero"].Length - 3);
Look(first); first.Save("one"); Look(first); first.Save("two"); Look(second); second.Save("three"); Look(second); Look(first);
Cut(); Look(second); second.Save("four"); Look(second); Cut(); Look(second); Console.WriteLine(store.ContainsKey("hero.unread") ? "unread" : "none");

var things = new (string id, double start, double grow, double gain)[] { ("hen", 10, 1.15, 0.3), ("cow", 150, 1.14, 3), ("barn", 2400, 1.13, 25) };
foreach (string kind in new[] { "sound", "dear", "free", "rich" })
{
    double Price(Farm s, int i) => things[i].start * Math.Pow(things[i].grow, s.Owned[i]);
    var shop = new Shop<Farm>
    {
        Start = () => new Farm(), Money = s => s.Money, Copy = s => new Farm { Money = s.Money, Gem = s.Gem, Owned = s.Owned.ToArray() },
        Earn = (s, seconds) => s.Money += seconds * (0.5 + things.Select((it, i) => it.gain * s.Owned[i]).Aggregate(0.0, (a, b) => a + b)) * (kind == "rich" ? 40 : 1) * (s.Gem ? 2 : 1),
        Away = (s, seconds) => s.Money += Math.Min(seconds, 3600) * 0.1,
        Offers = s => things.Select((it, i) => new Offer { Id = it.id, Price = Price(s, i), Gain = it.gain }).Where((_, i) => kind != "rich" || s.Owned[i] < 4).Concat(s.Gem ? new Offer[0] : new[] { new Offer { Id = "gem", Price = 2, Real = true } }).ToList(),
        Buy = (s, id) =>
        {
            if (id == "gem") return s.Gem = true;
            int i = Array.FindIndex(things, it => it.id == id);
            double cost = Price(s, i);
            if (kind != "free" && s.Money < cost) return false;
            s.Owned[i]++; s.Money -= cost * (kind == "dear" ? 1.5 : 1);
            return true;
        },
        Goals = { ("hen", s => s.Owned[0] > 0), ("cow", s => s.Owned[1] > 0), ("barn", s => s.Owned[2] > 0), ("five", s => s.Owned[2] >= 5) },
    };
    var (problems, buyers) = Economy.Run(shop, days: 2);
    foreach (string line in problems) Console.WriteLine(line);
    foreach (Buyer it in buyers) Console.WriteLine($"{it.Name} {string.Join(" ", it.Goals.Values.Select(at => at is double n ? Text(n) : "never"))} {Text(it.Played)} {it.Bought}");
}

{
    var (dice, slots, queue, book) = (new Dice { Now = 5 }, new[] { 3, 5, 8, 5 }.Select(room => new Slot { Room = room }).ToList(), new List<Guest>(), new Book { Money = 100 });
    var (items, values) = (new[] { "egg", "tea", "rice" }, new long[] { 1, 2, 5, 10, 20, 50 });
    for (int n = 0; n < 1500; n++)
    {
        string item = dice.Pick(items);
        int many = (int)(dice.Roll() * 7), sum = (int)(dice.Roll() * 120);
        var did = new[] { Shelf.Put(slots, item, many), Shelf.Take(slots, dice.Pick(items), (int)(dice.Roll() * 6), dice.Roll() < 0.7), Shelf.Space(slots, item), Shelf.Count(slots, item) };
        bool came = Queue.Join(queue, new Guest { Id = n, Patience = 1 + dice.Roll() * 9 }, 4);
        var gone = Queue.Wait(queue, 1).Select(it => it.Id);
        bool paid = book.Pay(sum, item);
        if (!paid) book.Earn(sum, "sales");
        if (n % 9 == 8) book.CloseDay(3);
        Console.WriteLine($"{string.Join(" | ", did)} | {Bit(came)} | gone {string.Join(" ", gone)} | {string.Join(" ", queue.Select(it => it.Id))} | {Bit(paid)} | {book.Money} | {book.Day} | {string.Join(" ", book.Lines.Select(it => $"{it.Why} {it.Sum}"))} | {string.Join(" ", book.Past.Select(it => it.Money))} | {string.Join(" ", slots.Select(it => $"{(it.Item == "" ? "-" : it.Item)} {it.Count}"))} | {string.Join(" ", Book.Notes(sum, values))} | {string.Join(" ", Book.Handed(sum + 1, values))}");
    }
}

foreach (string fault in new[] { "sound", "debt", "clock", "stuck", "error", "poor", "broken", "free" })
{
    var outside = new Dice { Now = 77 };
    var game = new Simulation<Stand>
    {
        Start = seed => new Stand { Dice = new Dice { Now = seed + 1 } },
        Step = (s, seconds) =>
        {
            if (s.Time >= 60) return;
            s.Time += seconds;
            if ((fault == "clock" ? outside : s.Dice).Roll() < seconds / 5) s.Waiting++;
            if (fault == "free" && s.Time >= 60) s.Money += 500;
            if (s.Time < 60) return;
            long rent = fault == "poor" ? 500 : 10;
            if (s.Money >= rent || fault == "debt") s.Money -= rent; else s.IsOver = true;
            s.Waiting = 0;
        },
        Choices = s =>
        {
            var list = new List<Choice>();
            if (s.Time < 60 && ((s.Waiting > 0 && s.Cups > 0) || fault == "error")) list.Add(new Choice { Id = "sell", Worth = 2 });
            if (s.Money >= 5 && s.Cups < 20) list.Add(new Choice { Id = "buy", Worth = s.Cups < 5 ? 3 : 0 });
            if (s.Time >= 60) list.Add(new Choice { Id = "next", Worth = 1, Must = true });
            return s.Time >= 60 && fault == "stuck" && s.Day == 3 ? new List<Choice>() : list;
        },
        Act = (s, id) =>
        {
            if (id == "buy") { s.Money -= 5; s.Cups += 5; }
            if (id == "sell") { if (s.Waiting == 0) throw new Exception("nobody there"); s.Cups--; s.Waiting--; s.Money += 3; }
            if (id == "next") { s.Day++; s.Time = 0; }
        },
        Day = s => s.Day, Money = s => s.Money, IsOver = s => s.IsOver,
        Save = s => JsonSerializer.Serialize(s, new JsonSerializerOptions { IncludeFields = true }), Load = text => JsonSerializer.Deserialize<Stand>(text, new JsonSerializerOptions { IncludeFields = true }),
        Check = s => fault == "broken" && s.Cups > 8 ? new[] { "too many cups" } : new string[0],
    };
    var (problems, keepers) = Days.Play(game, days: 10, seed: 4, dayLong: 200);
    foreach (string it in problems) Console.WriteLine($"{fault}: {it.Replace("UnityEngine.Random", "Math.random()")}");
    foreach (Keeper it in keepers) Console.WriteLine($"{fault} {it.Name} {it.Days} {(it.IsOver ? "over" : "open")} {it.Actions} {string.Join(" ", it.Money)}");
}

sealed class Guest : IWaits { public int Id; public double Patience { get; set; } }
sealed class Stand { public Dice Dice = new Dice(); public int Day = 1, Cups = 4, Waiting; public double Time; public long Money = 20; public bool IsOver; }
sealed class Farm { public double Money = 5; public int[] Owned = new int[3]; public bool Gem; }
sealed class Room { public string[] Rows = null; public Keys[] Keys = null; }
sealed class Walk { public Room[] Input = null; }
sealed class Turn { public double Base = 0, Armour = 0, Xp = 0, Left = 0, Every = 0, Dt = 0; public Change[] Changes = null; public string Effect = null, Event = null; }
sealed class Hero { public Turn[] Input = null; }
sealed class All { public Walk Walk = null; public Hero Hero = null; }
