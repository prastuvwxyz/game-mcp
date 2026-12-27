using System;
using System.Collections.Generic;
using System.Linq;

namespace Kit
{
    // The rules of kit/web/shop.js in C#: slots on shelves, a queue, whole coins, the book of the day. No UnityEngine, so it runs in tests and on a server.
    // Keep all of a shop in [Serializable] classes with public fields: then JsonUtility.ToJson(shop) is the save. Guide: simulator.

    /// <summary>Dice inside the state, so a loaded game goes on like the first one. Now is a whole number from 1.</summary>
    [Serializable]
    public sealed class Dice
    {
        public long Now = 1;
        public double Roll() { Now = Now * 48271 % 2147483647; return Now / 2147483647.0; }
        public T Pick<T>(IReadOnlyList<T> list) => list[(int)Math.Floor(Roll() * list.Count)];
    }

    /// <summary>A slot holds one kind. Item "" is an empty slot.</summary>
    [Serializable] public sealed class Slot { public string Item = ""; public int Count, Room; }

    public static class Shelf
    {
        static void Whole(int count) { if (count < 0) throw new ArgumentException($"{count} is not a count"); }
        public static int Count(IEnumerable<Slot> slots, string item) => slots.Where(it => it.Item == item).Sum(it => it.Count);
        /// <summary>Room for more of this kind, in its own slots and in empty ones.</summary>
        public static int Space(IEnumerable<Slot> slots, string item) => slots.Where(it => it.Item == item || it.Item == "").Sum(it => it.Room - it.Count);
        /// <summary>Fills the slots of this kind first, then empty ones. Gives what did not fit.</summary>
        public static int Put(IReadOnlyList<Slot> slots, string item, int many = 1)
        {
            Whole(many);
            foreach (Slot slot in slots.Where(it => it.Item == item).Concat(slots.Where(it => it.Item == "")).ToList())
            {
                int fits = Math.Min(many, slot.Room - slot.Count);
                if (fits > 0) { slot.Item = item; slot.Count += fits; many -= fits; }
            }
            return many;
        }
        /// <summary>Takes from the slot with the least, so slots become free. Gives how many it got. keep: an empty slot stays reserved for its kind.</summary>
        public static int Take(IReadOnlyList<Slot> slots, string item, int many = 1, bool keep = true)
        {
            Whole(many);
            int got = 0;
            foreach (Slot slot in slots.Where(it => it.Item == item).OrderBy(it => it.Count).ToList())
            {
                int some = Math.Min(many - got, slot.Count);
                slot.Count -= some; got += some;
                if (slot.Count == 0 && !keep) slot.Item = "";
            }
            return got;
        }
    }

    /// <summary>The place in the list is the place in the queue: no gaps, no two on one spot. In Unity the n-th person walks to the n-th marker.</summary>
    public interface IWaits { double Patience { get; set; } }
    public static class Queue
    {
        public static bool Join<T>(List<T> queue, T person, int most) { if (queue.Count >= most) return false; queue.Add(person); return true; }
        /// <summary>Time passes for all. Those who had enough leave, and are given back.</summary>
        public static List<T> Wait<T>(List<T> queue, double seconds) where T : IWaits
        {
            foreach (T it in queue) it.Patience -= seconds;
            List<T> gone = queue.Where(it => it.Patience <= 0).ToList();
            foreach (T it in gone) queue.Remove(it);
            return gone;
        }
    }

    [Serializable] public sealed class Line { public string Why; public long Sum; }
    [Serializable] public sealed class PastDay { public int Day; public long Money; public List<Line> Lines; }

    /// <summary>Whole coins only, and every coin has a reason.</summary>
    [Serializable]
    public sealed class Book
    {
        public long Money;
        public int Day = 1;
        public List<Line> Lines = new List<Line>();
        public List<PastDay> Past = new List<PastDay>();

        static long Coins(long amount) => amount >= 0 ? amount : throw new ArgumentException($"{amount} is not an amount of money");
        void Note(string why, long sum)
        {
            Line line = Lines.Find(it => it.Why == why);
            if (line == null) Lines.Add(line = new Line { Why = why });
            line.Sum += sum;
        }
        public void Earn(long amount, string why) { Money = checked(Money + Coins(amount)); Note(why, amount); }
        /// <summary>False, and nothing happens, when there is not enough.</summary>
        public bool Pay(long amount, string why)
        {
            if (Coins(amount) > Money) return false;
            Money -= amount; Note(why, -amount);
            return true;
        }
        /// <summary>Ends the day: its lines go to Past, and the next day begins. keep: how many days to remember.</summary>
        public PastDay CloseDay(int keep = 7)
        {
            var day = new PastDay { Day = Day, Money = Money, Lines = Lines };
            Past.Add(day);
            if (Past.Count > keep) Past.RemoveRange(0, Past.Count - keep);
            Lines = new List<Line>(); Day++;
            return day;
        }

        /// <summary>The fewest notes that make this amount, large ones first; null when it cannot be made. For money like 1, 2, 5, 10, 20, 50.</summary>
        public static List<long> Notes(long amount, IEnumerable<long> values)
        {
            var list = new List<long>();
            foreach (long value in values.OrderByDescending(it => it)) while (amount >= value) { list.Add(value); amount -= value; }
            return amount == 0 ? list : null;
        }
        /// <summary>What people hand over: the sum itself, or the next round sum above it.</summary>
        public static List<long> Handed(long total, IEnumerable<long> values) => new[] { total }.Concat(values.OrderBy(it => it).Select(it => (total + it - 1) / it * it)).Distinct().ToList();
    }
}
