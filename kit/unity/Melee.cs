using System;
using System.Collections.Generic;
using System.Linq;

namespace Kit
{
    // The rules of kit/web/melee.js in C#. Places are x, y on the ground (in Unity pass position.x and position.z) and an angle in radians.
    // No UnityEngine, so it runs in tests and on a server.

    public struct Place { public double X, Y, Angle; public Place(double x, double y, double angle = 0) => (X, Y, Angle) = (x, y, angle); }

    public static class Melee
    {
        static double Turned(double angle) => Math.Atan2(Math.Sin(angle), Math.Cos(angle));
        static double Far(double x, double y) => Math.Sqrt(x * x + y * y);

        /// <summary>Which side of it faces me: "front" within block, the whole angle that a block covers.</summary>
        public static string SideOf(Place me, Place it, double block = 2.1) => Math.Abs(Turned(Math.Atan2(me.Y - it.Y, me.X - it.X) - it.Angle)) <= block / 2 ? "front" : "back";

        /// <summary>A blow in an arc before me, from the middle of one to the edge of the other. Null, or the side it lands on.</summary>
        public static string Reaches(Place me, Place it, double range = 1.5, double arc = 1.8, double body = 0.4)
        {
            double dx = it.X - me.X, dy = it.Y - me.Y, far = Far(dx, dy);
            if (far > range + body) return null;
            double wide = far <= body ? Math.PI : Math.Asin(body / far);
            return Math.Abs(Turned(Math.Atan2(dy, dx) - me.Angle)) <= arc / 2 + wide ? SideOf(me, it) : null;
        }

        /// <summary>Did a blade pass through a round body between two steps? was and now are x, y, x, y of hilt and tip.</summary>
        public static bool Sweeps(double[] was, double[] now, Place it, double body = 0.4)
        {
            var corners = new (double x, double y)[] { (was[0], was[1]), (was[2], was[3]), (now[2], now[3]), (now[0], now[1]) };
            double Cross((double x, double y) a, (double x, double y) b) => (b.x - a.x) * (it.Y - a.y) - (b.y - a.y) * (it.X - a.x);
            bool Inside(int i, int j, int k)
            {
                double a = Cross(corners[i], corners[j]), b = Cross(corners[j], corners[k]), c = Cross(corners[k], corners[i]);
                return (a != 0 || b != 0 || c != 0) && ((a >= 0 && b >= 0 && c >= 0) || (a <= 0 && b <= 0 && c <= 0));
            }
            if (Inside(0, 1, 2) || Inside(0, 2, 3)) return true;
            for (int i = 0; i < 4; i++)
            {
                var (ax, ay) = corners[i];
                double dx = corners[(i + 1) % 4].x - ax, dy = corners[(i + 1) % 4].y - ay, along = dx * dx + dy * dy;
                double t = along > 0 ? Math.Max(0, Math.Min(1, ((it.X - ax) * dx + (it.Y - ay) * dy) / along)) : 0;
                if (Far(ax + dx * t - it.X, ay + dy * t - it.Y) <= body) return true;
            }
            return false;
        }

        /// <summary>
        /// Helps a blow to land: the index of the best target in front (or -1), and the angle to strike at, turned by turn at most.
        /// Leave me out of others. Against people keep turn small and the same for all.
        /// </summary>
        public static (int target, double angle) Aim(Place me, IReadOnlyList<Place> others, double range = 2.5, double field = 1.05, double turn = 0.8)
        {
            int target = -1;
            double best = double.PositiveInfinity, off = 0;
            for (int i = 0; i < others.Count; i++)
            {
                double dx = others[i].X - me.X, dy = others[i].Y - me.Y, far = Far(dx, dy), side = Turned(Math.Atan2(dy, dx) - me.Angle);
                double score = far / range + Math.Abs(side) / field;
                if (far > range || Math.Abs(side) > field || score >= best) continue;
                (target, best, off) = (i, score, side);
            }
            return (target, me.Angle + Math.Max(-turn, Math.Min(turn, off)));
        }
    }

    /// <summary>Whose turn it is: at most Limit attack at once. One that never gives its turn back loses it after some steps.</summary>
    public sealed class Turns
    {
        sealed class Turn { public string Id; public double Rank; public bool Begun; public int Left; }
        readonly List<Turn> _all = new List<Turn>();
        readonly int _most;
        public int Limit;
        public Turns(int limit = 2, int most = 180) => (Limit, _most) = (limit, most);
        public int Taken => _all.Count;
        public bool Has(string id) => _all.Exists(t => t.Id == id);

        /// <summary>rank: smaller is better placed. A better one takes the turn of one that has not begun.</summary>
        public bool Ask(string id, double rank = 0)
        {
            if (Has(id)) return true;
            if (Taken >= Limit)
            {
                Turn worst = _all.Where(t => !t.Begun).OrderByDescending(t => t.Rank).FirstOrDefault();
                if (worst == null || worst.Rank <= rank) return false;
                _all.Remove(worst);
            }
            _all.Add(new Turn { Id = id, Rank = rank, Left = _most });
            return true;
        }
        /// <summary>The attack is seen from now on: nobody takes this turn away.</summary>
        public void Begin(string id) { Turn turn = _all.Find(t => t.Id == id); if (turn != null) turn.Begun = true; }
        /// <summary>After the attack, when hurt, and when dead.</summary>
        public void Give(string id) => _all.RemoveAll(t => t.Id == id);
        public void Step() => _all.RemoveAll(t => --t.Left <= 0);
    }

    /// <summary>Health in two layers: Now falls at once, Late waits and then follows. Both from 0 to 1.</summary>
    public sealed class Bar
    {
        public double Now = 1, Late = 1;
        int _wait;
        public void Set(double share)
        {
            if (share < Now) _wait = 24;
            Now = Math.Max(0, Math.Min(1, share));
            if (Late < Now) Late = Now;
        }
        public void Step() { if (_wait > 0) _wait--; else Late = Math.Max(Now, Late - 0.012); }
    }

    public sealed class Number { public string To, Kind; public int Amount, Age, Hits = 1, Lane; }

    /// <summary>Damage numbers. Hits on one body within 18 steps become one number; the oldest go first.</summary>
    public sealed class Numbers
    {
        public readonly List<Number> All = new List<Number>();
        readonly int _most, _life;
        int _count;
        public Numbers(int most = 20, int life = 45) => (_most, _life) = (most, life);
        public Number Add(string to, int amount, string kind = "hit")
        {
            Number old = All.Find(n => n.To == to && n.Kind == kind && n.Age < 18);
            if (old != null) { old.Amount += amount; old.Age = 0; old.Hits++; return old; }
            var made = new Number { To = to, Amount = amount, Kind = kind, Lane = _count++ % 3 - 1 };
            All.Add(made);
            if (All.Count > _most) All.RemoveAt(0);
            return made;
        }
        public void Step() { foreach (Number n in All) n.Age++; All.RemoveAll(n => n.Age >= _life); }
    }
}
