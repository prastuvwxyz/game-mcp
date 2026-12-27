using System;
using System.Collections.Generic;

namespace Kit
{
    // The rules of kit/web/fight.js in C#: the same steps, the same numbers. No UnityEngine, so it runs in tests and on a server.
    // Call Step from FixedUpdate at 60 a second (Time.fixedDeltaTime = 1f / 60), then Fight.Exchange.

    /// <summary>How long a victim is stunned, by a hit or behind a block, and how long both freeze. In steps.</summary>
    public sealed class Level { public int Stun, Block, Stop; }

    /// <summary>When a move may end early, and into what. On: "hit", "touch" (a block too) or "any".</summary>
    public sealed class Cancel { public int From, To; public string On = "hit"; public Dictionary<string, string> Into = new Dictionary<string, string>(); }

    /// <summary>One attack as data. Before is what the victim sees coming. Guard and Poise: -1 takes the usual. Write moves in code: the Inspector cannot keep the dictionary in Cancel.</summary>
    public sealed class Move
    {
        public int Before, Active = 1, After, Level, Damage, Armour, Guard = -1, Poise = -1, Open = 40;
        public double Push;
        public bool Unblockable;
        public Cancel Cancel;
    }

    public sealed class Blow { public string From, To, Move, Kind; public int Damage, Stop, Combo; public double Push; public bool IsLast; }

    public sealed class Fighter
    {
        public static readonly Level[] Levels =
        {
            new Level { Stun = 12, Block = 9, Stop = 3 }, new Level { Stun = 16, Block = 13, Stop = 6 },
            new Level { Stun = 21, Block = 18, Stop = 9 }, new Level { Stun = 32, Block = 22, Stop = 13 },
        };

        public readonly string Id;
        public readonly Dictionary<string, Move> Moves;
        /// <summary>Which move a button begins.</summary>
        public readonly Dictionary<string, string> Starts;
        public int MaxHp = 100, Buffer = 8, Parry = 10, DodgeSteps = 26, DodgeFrom = 2, DodgeTo = 14, MaxPoise;
        public double MaxGuard = 50, Chip;

        public string State = "free", Current, Result;
        public int Hp, Poise, At, Left, Stop, Combo, Window;
        public double Guard;
        public bool Guarding;
        readonly HashSet<string> _struck = new HashSet<string>();
        string _wish;
        int _wishLeft, _calm = 999, _rest = 999;

        public Fighter(string id, Dictionary<string, Move> moves, Dictionary<string, string> starts, int hp = 100, int poise = 0, double guard = 50)
        {
            (Id, Moves, Starts, Hp, MaxHp, Poise, MaxPoise, Guard, MaxGuard) = (id, moves, starts, hp, hp, poise, poise, guard, guard);
            foreach (var (name, m) in moves)
            {
                if (m.Before < 0 || m.Active < 1 || m.After < 0 || m.Level < 0 || m.Level >= Levels.Length) throw new ArgumentException($"move {name}: at least 1 active, and a level that exists");
                if (m.Cancel != null) foreach (string next in m.Cancel.Into.Values) if (next != "dodge" && !moves.ContainsKey(next)) throw new ArgumentException($"move {name}: no move {next}");
            }
        }

        public string Phase
        {
            get
            {
                if (State != "attack") return null;
                Move m = Moves[Current];
                return At < m.Before ? "before" : At < m.Before + m.Active ? "active" : "after";
            }
        }

        public bool IsSafe => State == "dodge" && At >= DodgeFrom && At < DodgeTo;

        /// <summary>A button. Too early, it is kept for a few steps; the newest wins. Holding a block is Guarding = true.</summary>
        public void Press(string button) { (_wish, _wishLeft) = (button, Buffer); Listen(); }

        /// <summary>One step of 1/60 s, for everyone, before Exchange.</summary>
        public void Step()
        {
            if (State == "dead") return;
            if (Stop > 0) { Stop--; return; }
            At++; _calm++; _rest++;
            if (_calm > 150) Poise = MaxPoise;
            if (_calm > 90 && State != "block") Guard = Math.Min(MaxGuard, Guard + 0.5);
            bool isOver = State switch
            {
                "attack" => At >= Moves[Current].Before + Moves[Current].Active + Moves[Current].After,
                "dodge" => At >= DodgeSteps,
                "block" => At >= Left && !Guarding,
                "free" => false,
                _ => At >= Left,
            };
            if (isOver) Enter("free");
            Listen();
            if (State == "free" && Guarding)
            {
                Window = _rest < 30 ? Parry >> 1 : Parry;
                _rest = 0;
                Enter("block");
            }
            if (_wish != null && --_wishLeft < 0) _wish = null;
        }

        void Enter(string state, int left = 0, string move = null)
        {
            if (state != "stun") Combo = 0;
            (State, Left, Current, At, Result) = (state, left, move, 0, null);
            _struck.Clear();
            if (state == "stun" || state == "open" || state == "dead") _wish = null;
        }

        void Listen()
        {
            if (_wish == null || Stop > 0) return;
            string next = null;
            if (State == "free" || (State == "block" && At >= Left)) { if (_wish == "dodge") next = "dodge"; else Starts.TryGetValue(_wish, out next); }
            else if (State == "attack")
            {
                Cancel c = Moves[Current].Cancel;
                if (c != null && At >= c.From && At <= c.To && (c.On == "any" || (c.On == "touch" ? Result != null : Result == "hit"))) c.Into.TryGetValue(_wish, out next);
            }
            if (next == null) return;
            _wish = null;
            Enter(next == "dodge" ? next : "attack", 0, next);
        }

        /// <summary>
        /// All blows of this step, after everyone's Step. touches(from, to, move) is the game's: null, "front" or "back" of the victim.
        /// One swing hits a body once. Two who hit each other in the same step both get hurt.
        /// </summary>
        public static List<Blow> Exchange(IReadOnlyList<Fighter> fighters, Func<Fighter, Fighter, string, string> touches)
        {
            var blows = new List<(Fighter from, string move, Fighter to, bool isFacing)>();
            foreach (Fighter from in fighters)
            {
                if (from.Phase != "active" || from.Stop > 0) continue;
                foreach (Fighter to in fighters)
                {
                    if (to == from || to.State == "dead" || to.IsSafe || from._struck.Contains(to.Id)) continue;
                    string side = touches(from, to, from.Current);
                    if (side != null) blows.Add((from, from.Current, to, side != "back"));
                }
            }
            foreach (var blow in blows) blow.from._struck.Add(blow.to.Id);
            var told = new List<Blow>();
            foreach (var (from, move, to, isFacing) in blows) if (to.State != "dead") told.Add(Hit(from, move, to, isFacing));
            return told;
        }

        static Blow Hit(Fighter from, string name, Fighter to, bool isFacing)
        {
            Move move = from.Moves[name];
            Level level = Levels[move.Level];
            Blow Told(string kind, int damage = 0) => new Blow { From = from.Id, To = to.Id, Move = name, Kind = kind, Damage = damage, Push = kind == "hit" || kind == "block" ? move.Push : 0, Stop = level.Stop, Combo = to.Combo, IsLast = to.State == "dead" };
            void Freeze() => from.Stop = to.Stop = level.Stop;
            if (to.State == "block" && isFacing && !move.Unblockable)
            {
                if (to.At < to.Window)
                {
                    if (from.State != "dead") from.Enter("open", move.Open);
                    to.Enter("free"); to._rest = 999; Freeze();
                    return Told("parry");
                }
                from.Result ??= "block"; to._calm = 0;
                to.Guard -= move.Guard >= 0 ? move.Guard : move.Damage;
                if (to.Guard <= 0) { to.Guard = to.MaxGuard; to.Enter("open", 70); Freeze(); return Told("break"); }
                int chip = Math.Min(to.Hp - 1, (int)Math.Floor(move.Damage * to.Chip)); // a block never kills
                to.Hp -= chip; to.Left = to.At + level.Block; to.Window = 0; Freeze();
                return Told("block", chip);
            }
            from.Result = "hit";
            int damage = Math.Max(1, (int)Math.Floor(move.Damage * (10 - Math.Min(5, to.Combo)) / 10.0 + 0.5));
            to.Hp = Math.Max(0, to.Hp - damage); to._calm = 0;
            if (to.Hp == 0) { to.Enter("dead"); Freeze(); return Told("hit", damage); }
            int armour = to.Phase == "active" ? to.Moves[to.Current].Armour : 0;
            if (to.State != "stun" && to.Poise > 0) to.Poise -= move.Poise >= 0 ? move.Poise : 10 * (move.Level + 1);
            if (armour > move.Level || (to.State != "stun" && to.Poise > 0)) { from.Stop = level.Stop; return Told("armour", damage); }
            to.Poise = to.MaxPoise; to.Combo++;
            to.Enter("stun", level.Stun); Freeze();
            return Told("hit", damage);
        }
    }
}
