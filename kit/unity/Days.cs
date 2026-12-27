using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace Kit
{
    // kit/web/days.js in C#: lets four keepers run a shop, a farm or a station for days in a moment, and tells where the game gets stuck.
    // For an Edit Mode test; your own rules must run without a scene. Guide: simulator.

    /// <summary>What a player can do now. Worth: how good it is. Must: the game waits for it.</summary>
    public struct Choice { public string Id; public double Worth; public bool Must; }

    public sealed class Simulation<T>
    {
        public Func<int, T> Start;
        public Action<T, double> Step;
        public Func<T, IReadOnlyList<Choice>> Choices;
        public Action<T, string> Act;
        public Func<T, int> Day;
        public Func<T, long> Money;
        public Func<T, bool> IsOver = _ => false;
        /// <summary>Sentences about broken rules.</summary>
        public Func<T, IEnumerable<string>> Check = _ => new string[0];
        /// <summary>The whole state as text, and back. Once a day both must go on in the same way.</summary>
        public Func<T, string> Save;
        public Func<string, T> Load;
    }

    public sealed class Keeper { public string Name; public int Days, Actions; public bool IsOver; public List<long> Money = new List<long>(); internal string End; internal readonly List<(string kind, string what)> Found = new List<(string, string)>(); }

    public static class Days
    {
        delegate Choice? Chooses(List<Choice> choices, Func<double> dice);
        static Choice? First(List<Choice> all) => all.Count > 0 ? all[0] : (Choice?)null;
        static readonly (string name, double every, Chooses choose)[] Keepers =
        {
            ("good", 1, (all, dice) => First(all)),
            ("slow", 6, (all, dice) => First(all)),
            // Taps anything.
            ("hasty", 1, (all, dice) => (int)Math.Floor(dice() * all.Count) is var at && at < all.Count ? all[at] : (Choice?)null),
            // Only does what the game waits for.
            ("idle", 1, (all, dice) => First(all.Where(it => it.Must).ToList())),
        };
        static Func<double> Dice(int seed) { long a = seed % 2147483646 + 1; return () => (a = a * 48271 % 2147483647) / 2147483647.0; }

        static Keeper Run<T>(Simulation<T> game, (string name, double every, Chooses choose) how, int days, int seed, double tick, double dayLong, double quiet)
        {
            var me = new Keeper { Name = how.name };
            var (state, dice) = (game.Start(seed), Dice(seed));
            double since = 0, rest = 0, still = 0, left = 0, saveAt = dice() * dayLong / 2;
            T other = default;
            bool isSaved = false, isCompared = false;
            int day = game.Day(state);
            void Tell(string kind, string what) { if (!me.Found.Any(it => it.kind == kind)) me.Found.Add((kind, $"{what}, on day {game.Day(state)}")); } // the first of a kind says enough
            void Once(T it, Choice? act) { if (act is Choice now) game.Act(it, now.Id); game.Step(it, tick); }
            while (game.Day(state) <= days && !game.IsOver(state))
            {
                Choice? act = null;
                rest -= tick;
                List<Choice> choices = game.Choices(state).OrderByDescending(it => it.Worth).ToList();
                if (rest <= 1e-9) { act = how.choose(choices, dice); rest = how.every; if (act != null) me.Actions++; }
                still = choices.Count > 0 ? 0 : still + tick;
                if (Math.Abs(still - quiet) < tick / 2) Tell("quiet", $"nothing to do for {quiet.ToString(CultureInfo.InvariantCulture)} seconds");
                if (game.Save != null && !isSaved && since >= saveAt) (other, isSaved, left) = (game.Load(game.Save(state)), true, 20);
                try
                {
                    if (isSaved && left > 0) { Once(other, act); left -= tick; }
                    Once(state, act);
                }
                catch (Exception error) { Tell("error", $"{(act is Choice it ? $"{it.Id}: " : "")}{error.Message}"); break; }
                if (isSaved && left <= 0 && !isCompared) { isCompared = true; if (game.Save(other) != game.Save(state)) Tell("save", "a loaded game goes on differently"); }
                since += tick;
                long money = game.Money(state);
                if (money < 0) Tell("debt", $"the money is {money}");
                foreach (string it in game.Check(state)) Tell(it, it);
                if (game.Day(state) != day) { me.Money.Add(money); day = game.Day(state); since = 0; isSaved = isCompared = false; saveAt = dice() * dayLong / 2; }
                if (since > dayLong) { Tell("long", $"the day does not end within {dayLong.ToString(CultureInfo.InvariantCulture)} seconds"); break; }
            }
            (me.Days, me.IsOver, me.End) = (me.Money.Count, game.IsOver(state), game.Save?.Invoke(state) ?? string.Join(" ", me.Money));
            return me;
        }

        /// <summary>dayLong: no day may take longer, in seconds. quiet: seconds without anything to do. What is told is a place to look at, not a law.</summary>
        public static (List<string> problems, List<Keeper> keepers) Play<T>(Simulation<T> game, int days = 30, int seed = 1, double tick = 0.25, double dayLong = 900, double quiet = 60)
        {
            List<Keeper> all = Keepers.Select(it => Run(game, it, days, seed, tick, dayLong, quiet)).ToList();
            Keeper good = all[0], idle = all[3];
            // Who only does what the game waits for has little to do; that is no fault.
            var problems = all.SelectMany(it => it.Found.Select(f => (it.Name, f.kind, f.what))).Where(it => !(it.Name == "idle" && it.kind == "quiet")).GroupBy(it => it.kind).Select(same => $"{string.Join(", ", same.Select(it => it.Name))}: {same.First().what}").ToList();
            if (Run(game, Keepers[0], days, seed, tick, dayLong, quiet).End != good.End) problems.Add("the same seed gives another game: something asks UnityEngine.Random or the clock");
            if (good.IsOver) problems.Add($"the good keeper loses the shop after {good.Days} days");
            if (!idle.IsOver && idle.Money.LastOrDefault() >= 0.8 * good.Money.LastOrDefault()) problems.Add("doing nothing pays about as well as playing");
            return (problems, all);
        }
    }
}
