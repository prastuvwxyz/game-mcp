using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace Kit
{
    // kit/web/economy.js in C#: plays the economy of a game for days in a moment, with buyers of several kinds, and tells dead ends and money that piles up.
    // For an Edit Mode test; your own rules must run without a scene. Guide: balance.

    /// <summary>Gain: the extra money a second, for the saver. Real: costs real money.</summary>
    public struct Offer { public string Id; public double Price, Gain; public bool Real; }

    public sealed class Shop<T>
    {
        public Func<T> Start;
        /// <summary>Seconds of play. Away: seconds between two visits; leave it out when nothing happens then.</summary>
        public Action<T, double> Earn, Away;
        /// <summary>A copy that shares nothing with the first.</summary>
        public Func<T, T> Copy;
        public Func<T, double> Money;
        public Func<T, IReadOnlyList<Offer>> Offers;
        /// <summary>True when it was bought. It must refuse who cannot pay.</summary>
        public Func<T, string, bool> Buy;
        /// <summary>In the order players should get there.</summary>
        public List<(string name, Func<T, bool> isReached)> Goals = new List<(string, Func<T, bool>)>();
    }

    public sealed class Buyer
    {
        public string Name;
        /// <summary>Minutes of play; null for a goal that was not reached.</summary>
        public Dictionary<string, double?> Goals = new Dictionary<string, double?>();
        public double Played;
        public int Bought;
        internal readonly List<(string kind, string what)> Problems = new List<(string, string)>();
        internal void Tell(string kind, string what) { if (!Problems.Any(it => it.kind == kind)) Problems.Add((kind, what)); } // the first of a kind says enough
    }

    public static class Economy
    {
        const double Rich = 10, Wall = 8;
        const int RichFor = 600, MostBuys = 100;
        delegate Offer? Choice(List<Offer> offers, double money, Func<double> dice, int second);

        static string Text(double n) => n.ToString("R", CultureInfo.InvariantCulture);
        static double Whole(double n) => Math.Floor(n + 0.5);
        static double Minutes(double seconds) => Whole(seconds / 6) / 10;
        static Offer? Least(IEnumerable<Offer> all, Func<Offer, double> of) { var list = all.OrderBy(of).Take(1).ToArray(); return list.Length > 0 ? list[0] : (Offer?)null; }
        static Offer? Cheapest(IEnumerable<Offer> all) => Least(all, it => it.Price);

        static readonly Choice Greedy = (offers, money, dice, second) => Cheapest(offers.Where(it => it.Price <= money));
        static readonly (string name, Choice choose)[] Buyers =
        {
            ("greedy", Greedy),
            // Waits for what pays itself back first.
            ("saver", (offers, money, dice, second) => (Least(offers.Where(it => it.Gain > 0), it => it.Price / it.Gain) ?? Cheapest(offers)) is Offer best && best.Price <= money ? best : (Offer?)null),
            ("random", (offers, money, dice, second) => second % 10 == 0 && (int)Math.Floor(dice() * offers.Count) is var at && at < offers.Count && offers[at].Price <= money ? offers[at] : (Offer?)null),
            // Looks into the shop once in ten minutes.
            ("lazy", (offers, money, dice, second) => second % 600 == 0 ? Greedy(offers, money, dice, second) : null),
        };

        static Func<double> Dice(int seed) { long a = seed % 2147483646 + 1; return () => (a = a * 48271 % 2147483647) / 2147483647.0; }

        static Buyer Play<T>(Shop<T> game, string name, Choice choose, bool pays, int days, int visits, double minutes, double stuck, int seed, double most)
        {
            var me = new Buyer { Name = name };
            var (state, dice, tried, paid, reached) = (game.Start(), Dice(seed), new HashSet<string>(), new HashSet<string>(), new Dictionary<string, int>());
            int visit = (int)Whole(minutes * 60), total = days * visits * visit, second = 0, lastBuy = 0, rich = 0;
            List<Offer> Sale() => game.Offers(state).Where(it => !it.Real).ToList();
            string Now() => $"after {Text(Minutes(second))} minutes of play";
            void Look() { foreach (var (goal, isReached) in game.Goals) if (!reached.ContainsKey(goal) && isReached(state)) reached[goal] = second; }
            void Buy(Offer it)
            {
                double before = game.Money(state);
                game.Buy(state, it.Id);
                double after = game.Money(state), price = it.Real ? 0 : it.Price;
                if (it.Real ? after < before : Math.Abs(before - price - after) > 1e-6 * Math.Max(1, Math.Abs(before))) me.Tell("price", $"buying {it.Id} for {Text(it.Price)} took {Text(before - after)}");
                me.Bought++; lastBuy = second;
            }
            Look();
            while (second < total && reached.Count < game.Goals.Count)
            {
                if (second > 0 && second % visit == 0) game.Away?.Invoke(state, (86400.0 - visits * visit) / visits);
                game.Earn(state, 1);
                second++;
                double money = game.Money(state);
                string odd = double.IsNaN(money) || double.IsInfinity(money) ? Text(money) : money > most ? $"above {Text(most)}" : money < 0 ? "below zero" : null;
                if (odd != null) { me.Tell("number", $"the money is {odd} {Now()}"); break; }
                List<Offer> sale = Sale();
                if (sale.Any(it => !(it.Price > 0 && it.Price < double.PositiveInfinity))) { Offer bad = sale.First(it => !(it.Price > 0 && it.Price < double.PositiveInfinity)); me.Tell("wrong", $"{bad.Id} costs {Text(bad.Price)}"); break; }
                foreach (Offer it in sale)
                    if (it.Price > money && tried.Add(it.Id) && game.Buy(game.Copy(state), it.Id)) me.Tell($"unpaid {it.Id}", $"{it.Id} costs {Text(it.Price)}, and a player with {Text(money)} can buy it");
                if (pays) foreach (Offer it in game.Offers(state).Where(it => it.Real && !paid.Contains(it.Id)).ToList()) { paid.Add(it.Id); Buy(it); }
                int buys = 0;
                while (buys < MostBuys && choose(Sale(), game.Money(state), dice, second) is Offer it) { Buy(it); buys++; if (name == "random") break; }
                if (buys == MostBuys) { me.Tell("explodes", $"{MostBuys} things bought in one second {Now()}"); break; }
                Look();
                sale = Sale();
                double left = game.Money(state), dearest = sale.Select(it => it.Price).DefaultIfEmpty(0).Max();
                rich = left > Rich * dearest ? rich + 1 : 0;
                if (rich == RichFor) me.Tell("piles", $"money piles up {Now()}: {Text(Whole(left))} in hand, and {(sale.Count > 0 ? $"the dearest thing costs {Text(dearest)}" : "nothing to buy")}");
                if (second - lastBuy == stuck * 60) me.Tell("stuck", $"nothing bought for {Text(stuck)} minutes {Now()}: {Text(Whole(left * 10) / 10)} in hand, {(Cheapest(sale) is Offer next ? $"the cheapest thing, {next.Id}, costs {Text(next.Price)}" : "nothing on sale")}");
            }
            Look();
            if (name != "lazy") Pace(game.Goals.Where(it => reached.ContainsKey(it.name)).Select(it => (it.name, (double)reached[it.name])).ToList(), me); // the lazy one shops by the clock
            foreach (var (goal, _) in game.Goals) me.Goals[goal] = reached.TryGetValue(goal, out int at) ? Minutes(at) : (double?)null;
            me.Played = Minutes(second);
            return me;
        }

        static void Pace(List<(string name, double at)> goals, Buyer me)
        {
            var times = goals.Select((it, i) => (it.name, wait: it.at - (i > 0 ? goals[i - 1].at : 0))).ToList();
            for (int i = 1; i < times.Count; i++) if (times[i].wait > Wall * Math.Max(times[i - 1].wait, 60)) me.Tell("wall", $"a wall before {times[i].name}: {Text(Minutes(times[i].wait))} minutes, and the goal before took {Text(Minutes(times[i - 1].wait))}");
            if (times.Count > 2 && times[times.Count - 1] is var last && last.wait < times[0].wait / 2) me.Tell("faster", $"goals come faster and faster: {times[0].name} took {Text(Minutes(times[0].wait))} minutes, and {last.name} {Text(Minutes(last.wait))} after the one before");
        }

        /// <summary>What is told is a place to look at, not a law. stuck: minutes without a purchase. most: money above it is told. The same seed gives the same result.</summary>
        public static (List<string> problems, List<Buyer> buyers) Run<T>(Shop<T> game, int days = 7, int visits = 3, double minutes = 20, double stuck = 30, int seed = 1, double most = 9007199254740991)
        {
            if (!(days > 0 && visits > 0 && minutes > 0 && visits * minutes <= 1440)) throw new ArgumentException("days, visits and minutes must fit in a day");
            if (game.Goals.Count == 0) throw new ArgumentException("give at least one goal");
            List<Buyer> all = Buyers.Select(it => Play(game, it.name, it.choose, false, days, visits, minutes, stuck, seed, most)).ToList();
            string last = game.Goals[game.Goals.Count - 1].name;
            bool isFree = all.Any(it => it.Goals[last] != null);
            if (game.Offers(game.Start()).Any(it => it.Real)) all.Add(Play(game, "payer", Greedy, true, days, visits, minutes, stuck, seed, most));
            var problems = all.SelectMany(it => it.Problems.Select(p => (it.Name, p.kind, p.what))).GroupBy(it => it.kind).Select(same => $"{string.Join(", ", same.Select(it => it.Name))}: {same.First().what}").ToList();
            if (!isFree) problems.Add($"nobody reaches {last} in {days} days without paying");
            return (problems, all);
        }
    }
}
