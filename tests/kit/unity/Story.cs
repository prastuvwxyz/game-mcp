using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.Json;
using Kit;

// Plays the inputs that tests/kit/web/story.js wrote, with the C# rules, and prints what happened: one line for each step.
var both = JsonSerializer.Deserialize<Both>(File.ReadAllText(args[0]), new JsonSerializerOptions { IncludeFields = true, PropertyNameCaseInsensitive = true });
Story story = both.Fight;
Fighter[] Make() => new[] { "a", "b", "c" }.Select((id, i) => new Fighter(id, story.Moves, story.Starts, 160, i * 30, 25) { Chip = i == 1 ? 0.2 : 0 }).ToArray();
Fighter[] all = Make();
foreach (Input now in story.Input)
{
    if (all.Count(f => f.State != "dead") < 2) all = Make();
    for (int i = 0; i < 3; i++)
    {
        all[i].Guarding = now.Guard[i];
        if (now.Press[i] != "") all[i].Press(now.Press[i]);
    }
    foreach (Fighter f in all) f.Step();
    List<Blow> blows = Fighter.Exchange(all, (from, to, _) => now.Sides[Array.IndexOf(all, from) * 3 + Array.IndexOf(all, to)] is var side && side != "" ? side : null);
    Console.WriteLine(string.Join(" | ", all.Select(f => $"{f.State} {f.Current} {f.At} {f.Hp} {f.Poise} {f.Guard} {f.Stop} {f.Combo} {f.Window}").Concat(blows.Select(b => $"{b.From} {b.To} {b.Move} {b.Kind} {b.Damage} {b.Push} {b.Stop} {b.Combo} {(b.IsLast ? "last" : "")}"))));
}

var (turns, bar, numbers) = (new Turns(2, 40), new Bar(), new Numbers(4, 45));
string Short(double n) { string text = n.ToString("F6", CultureInfo.InvariantCulture); return text == "-0.000000" ? "0.000000" : text; }
foreach (Moment now in both.Around.Input)
{
    Place me = now.Places[0];
    Place[] others = now.Places.Skip(1).ToArray();
    var (target, angle) = Melee.Aim(me, others);
    bool asked = turns.Ask(now.Ask, now.Rank);
    if (now.Begin != "") turns.Begin(now.Begin);
    if (now.Give != "") turns.Give(now.Give);
    if (now.Share >= 0) bar.Set(now.Share);
    if (now.Hit != "") numbers.Add(now.Hit, now.Amount);
    turns.Step(); bar.Step(); numbers.Step();
    var told = others.Select(it => $"{Melee.SideOf(me, it)} {Melee.Reaches(me, it) ?? "no"} {(Melee.Sweeps(now.Blade.Take(4).ToArray(), now.Blade.Skip(4).ToArray(), it) ? "true" : "false")}").ToList();
    told.AddRange(new[] { target.ToString(), Short(angle), asked ? "true" : "false", string.Concat(new[] { "a", "b", "c", "d" }.Where(turns.Has)), Short(bar.Now), Short(bar.Late) });
    told.AddRange(numbers.All.Select(it => $"{it.To} {it.Amount} {it.Age} {it.Hits} {it.Lane}"));
    Console.WriteLine(string.Join(" | ", told));
}

sealed class Moment { public Place[] Places = null; public double[] Blade = null; public string Ask = null, Begin = null, Give = null, Hit = null; public double Rank = 0, Share = 0; public int Amount = 0; }
sealed class Around { public Moment[] Input = null; }
sealed class Both { public Story Fight = null; public Around Around = null; }
sealed class Input { public string[] Press = null, Sides = null; public bool[] Guard = null; }
sealed class Story { public Dictionary<string, Move> Moves = null; public Dictionary<string, string> Starts = null; public Input[] Input = null; }
