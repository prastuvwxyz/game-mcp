using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace Kit
{
    // The rules of kit/web/rpg.js in C#: stats, levels, effects over time, quests and saves. No UnityEngine, so it runs in tests and on a server.

    /// <summary>What an item or an effect does to a stat: Add, or Percent (20 is a fifth more).</summary>
    [Serializable] public struct Change { public double Add, Percent; }

    public static class Rpg
    {
        /// <summary>Base, then everything that adds, then the sum of all percentages: the order of equipping never matters.</summary>
        public static double Stat(double start, IEnumerable<Change> changes)
        {
            double add = 0, percent = 0;
            foreach (Change it in changes) { add += it.Add; percent += it.Percent; }
            return Math.Max(0, (start + add) * (1 + percent / 100));
        }
        /// <summary>Armour that always helps and never makes anyone immortal: at armour = half, damage is halved.</summary>
        public static double Damage(double attack, double armour, double half = 100) => attack * half / (half + Math.Max(0, armour));
        /// <summary>Experience to go from this level to the next.</summary>
        public static double Needed(int level, double first = 100, double grow = 1.5) => Math.Floor(first * Math.Pow(level, grow) + 0.5);
        public static (int level, double xp) Gain(int level, double have, double xp, double first = 100, double grow = 1.5)
        {
            if (!(xp >= 0) || double.IsInfinity(xp)) throw new ArgumentException($"cannot gain {xp} xp");
            have += xp;
            while (have >= Needed(level, first, grow)) have -= Needed(level++, first, grow);
            return (level, have);
        }
        /// <summary>A quest is steps with an event and a count. Feed it what happens; done is true exactly once.</summary>
        public static (int step, int count, bool done) Advance(IReadOnlyList<(string happens, int count)> quest, int step, int count, string happened)
        {
            if (step >= quest.Count || quest[step].happens != happened) return (step, count, false);
            if (count + 1 < quest[step].count) return (step, count + 1, false);
            return (step + 1, 0, step + 1 == quest.Count);
        }
    }

    /// <summary>Poison, burning, healing on a T. The same id starts again instead of piling up.</summary>
    public sealed class Effects<T>
    {
        sealed class Effect { public string Id; public double Left, Every, Wait; public Action<T> Tick; }
        readonly List<Effect> all = new List<Effect>();

        public void Add(string id, double left, double every, Action<T> tick)
        {
            if (!(every > 0)) throw new ArgumentException($"effect {id} needs `every` above 0");
            var next = new Effect { Id = id, Left = left, Every = every, Wait = every, Tick = tick };
            int at = all.FindIndex(it => it.Id == id);
            if (at < 0) all.Add(next); else all[at] = next;
        }
        public bool Has(string id) => all.Any(it => it.Id == id);
        public void Update(T me, double dt)
        {
            foreach (Effect it in all.ToArray())
            {
                it.Wait -= Math.Min(dt, it.Left); // after a long frame, no more ticks than it had left
                it.Left -= dt;
                while (it.Wait <= 1e-9) { it.Tick(me); it.Wait += it.Every; }
                if (it.Left <= 1e-9) all.Remove(it);
            }
        }
    }

    /// <summary>
    /// Saves with a version. upgrades[n] turns the text of a save of version n into n + 1, so old players keep their game.
    /// The last good save stays until the new one is written, and one that cannot be read is kept as name.unread.
    ///   var saves = new Saves(PlayerPrefs.GetString, PlayerPrefs.SetString, "hero", 2, new() { [1] = old => ... });
    ///   saves.Save(JsonUtility.ToJson(hero));  hero = JsonUtility.FromJson&lt;Hero&gt;(saves.Load());  // null: nothing to load
    /// </summary>
    public sealed class Saves
    {
        readonly Func<string, string> get;
        readonly Action<string, string> set;
        readonly string name;
        readonly int version;
        readonly Dictionary<int, Func<string, string>> upgrades;

        public Saves(Func<string, string> get, Action<string, string> set, string name, int version, Dictionary<int, Func<string, string>> upgrades = null)
        {
            (this.get, this.set, this.name, this.version, this.upgrades) = (get, set, name, version, upgrades ?? new Dictionary<int, Func<string, string>>());
            for (int v = 1; v < version; v++) if (!this.upgrades.ContainsKey(v)) throw new ArgumentException($"no upgrade from version {v}");
        }
        /// <summary>First line: the version and the length, so a text that was cut off is noticed.</summary>
        string Read(string key)
        {
            string[] parts = (get(key) ?? "").Split(new[] { '\n' }, 2), head = parts[0].Split(' ');
            if (parts.Length < 2 || head.Length != 2 || !int.TryParse(head[0], out int from) || from < 1 || from > version || head[1] != parts[1].Length.ToString(CultureInfo.InvariantCulture)) return null;
            string data = parts[1];
            try { for (int v = from; v < version; v++) data = upgrades[v](data); } catch (Exception) { return null; }
            return data;
        }
        public void Save(string data)
        {
            string old = get(name);
            if (!string.IsNullOrEmpty(old)) set(Read(name) != null ? $"{name}.last" : $"{name}.unread", old);
            set(name, string.Format(CultureInfo.InvariantCulture, "{0} {1}\n{2}", version, data.Length, data));
        }
        public string Load() => Read(name) ?? Read($"{name}.last");
    }
}
