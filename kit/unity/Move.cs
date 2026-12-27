using System;

namespace Kit
{
    // The rules of kit/web/move.js in C#: a box in a world of tiles. y points up. No UnityEngine, so it runs in tests.
    // In Unity: call Platformer.Step from FixedUpdate, then set transform.position. No Rigidbody2D on the hero.

    /// <summary>What a tile is: Tile.Air, Tile.Wall, Tile.OneWay (a floor to jump through from below), or Tile.Slope: its height at both sides, 0 to 1.</summary>
    public readonly struct Tile
    {
        public enum Kinds { Air, Wall, OneWay, Slope }
        public readonly Kinds Kind;
        public readonly double Left, Right;
        Tile(Kinds kind, double left = 0, double right = 0) => (Kind, Left, Right) = (kind, left, right);
        public static readonly Tile Air = new Tile(Kinds.Air), Wall = new Tile(Kinds.Wall), OneWay = new Tile(Kinds.OneWay);
        /// <summary>Beside its high side goes a wall or the next slope.</summary>
        public static Tile Slope(double left, double right) => new Tile(Kinds.Slope, left, right);
    }
    public delegate Tile Solid(int x, int y);

    /// <summary>X, Y: the lowest corner. W, H: the size. Times are in seconds.</summary>
    public sealed class Body
    {
        public double X, Y, W = 0.6, H = 0.9, Vx, Vy;
        public int Face = 1;
        public bool Ground, CanDash;
        public double Drop, Dashing, Tired, Early, Late;
    }
    public struct Hit { public bool Left, Right, Up, Down, Jumped, Dashed; }
    /// <summary>X, Y: -1 to 1. Jump, Dash: just pressed. Held: jump is still down.</summary>
    public struct Keys { public double X, Y; public bool Jump, Held, Dash; }

    public static class World
    {
        const double Edge = 1e-6;
        static int Floor(double n) => (int)Math.Floor(n);
        static bool IsWall(Tile it) => it.Kind == Tile.Kinds.Wall;

        public static bool Touches(double x, double y, double w, double h, Solid solid, double tile = 1)
        {
            for (int cx = Floor(x / tile + Edge); cx < (x + w) / tile - Edge; cx++)
                for (int cy = Floor(y / tile + Edge); cy < (y + h) / tile - Edge; cy++) if (IsWall(solid(cx, cy))) return true;
            return false;
        }

        internal static (double floor, double top)? Slope(Body it, Solid solid, double tile, double below = 0)
        {
            double middle = (it.X + it.W / 2) / tile;
            int cx = Floor(middle), cy = Floor((it.Y - below) / tile + Edge);
            Tile on = solid(cx, cy);
            if (on.Kind != Tile.Kinds.Slope) return null;
            return ((cy + on.Left + (on.Right - on.Left) * (middle - cx)) * tile, (cy + 1) * tile);
        }

        /// <summary>On a slope the feet are lower than the tiles beside it: these are no walls then.</summary>
        internal static bool Blocked(Body it, double x, double y, Solid solid, double tile)
        {
            var there = new Body { X = x, Y = y, W = it.W, H = it.H };
            double feet = Slope(there, solid, tile)?.top ?? y;
            return Touches(x, feet, it.W, it.H - (feet - y), solid, tile);
        }

        /// <summary>The one-way floor that the feet pass on their way down, or null.</summary>
        internal static double? Landing(Body it, double y, double from, Solid solid, double tile)
        {
            int cy = Floor(from / tile + Edge) - 1;
            double top = (cy + 1) * tile;
            if (y >= top) return null;
            for (int cx = Floor(it.X / tile + Edge); cx < (it.X + it.W) / tile - Edge; cx++) if (solid(cx, cy).Kind == Tile.Kinds.OneWay) return top;
            return null;
        }

        internal static void Land(Body it, double y, ref Hit hit) { it.Y = y; it.Vy = 0; hit.Down = true; }

        /// <summary>Moves a box and stops it at walls and floors. nudge: a head that hits a corner by less slips past.</summary>
        public static Hit Slide(Body it, double dt, Solid solid, double tile = 1, double nudge = 0)
        {
            var hit = new Hit();
            int parts = Math.Max(1, (int)Math.Ceiling(Math.Max(Math.Abs(it.Vx), Math.Abs(it.Vy)) * dt / (tile * 0.45)));
            for (int i = 0; i < parts; i++)
            {
                if (it.Vx != 0)
                {
                    var was = Slope(it, solid, tile);
                    it.X += it.Vx * dt / parts;
                    // Over the top of a slope, onto the tile beside it.
                    if (was is var (_, high) && it.Y < high && IsWall(solid(Floor((it.X + it.W / 2) / tile), Floor(it.Y / tile + Edge)))) it.Y = high;
                    if (Blocked(it, it.X, it.Y, solid, tile))
                    {
                        if (it.Vx > 0) hit.Right = true; else hit.Left = true;
                        it.X = Back(it.X, it.W, it.Vx, tile); it.Vx = 0;
                    }
                }
                if (it.Vy != 0)
                {
                    double from = it.Y;
                    it.Y += it.Vy * dt / parts;
                    double? floor = it.Vy < 0 && !(it.Drop > 0) ? Landing(it, it.Y, from, solid, tile) : null;
                    if (Blocked(it, it.X, it.Y, solid, tile))
                    {
                        if (!(it.Vy > 0 && Slip(it, solid, tile, nudge)))
                        {
                            if (it.Vy > 0) hit.Up = true; else hit.Down = true;
                            it.Y = Back(it.Y, it.H, it.Vy, tile); it.Vy = 0;
                        }
                    }
                    else if (floor is double top) Land(it, top, ref hit);
                }
                if (Slope(it, solid, tile) is var (ground, _) && it.Y < ground) { if (it.Vy > 0) it.Y = ground; else Land(it, ground, ref hit); }
            }
            return hit;
        }
        static double Back(double at, double size, double speed, double tile) => speed > 0 ? Math.Floor((at + size) / tile - Edge) * tile - size : Math.Ceiling(at / tile - Edge) * tile;
        static bool Slip(Body it, Solid solid, double tile, double nudge)
        {
            foreach (double x in new[] { Math.Ceiling(it.X / tile - Edge) * tile, Math.Floor((it.X + it.W) / tile + Edge) * tile - it.W })
                if (Math.Abs(x - it.X) <= nudge && !Blocked(it, x, it.Y, solid, tile)) { it.X = x; return true; }
            return false;
        }
    }

    /// <summary>A platform hero. Gravity follows from the jump you want: Height, and Rise, the time to the top. DashSpeed 0: no dash.</summary>
    public sealed class Platformer
    {
        public double Speed = 6, Height = 2.5, Rise = 0.35, Fall = 1.6, Late = 0.1, Early = 0.1, Accelerate = 60, Nudge = 0.25, Through = 0.2;
        public double DashSpeed, DashTime = 0.15, DashWait = 0.2;

        static double Clamp(double n, double most) => Math.Max(-most, Math.Min(most, n));

        public Hit Step(Body it, Keys input, double dt, Solid solid, double tile = 1)
        {
            double gravity = 2 * Height / (Rise * Rise);
            double Less(double left) => Math.Max(0, left - dt);
            (it.Drop, it.Dashing, it.Tired, it.Early, it.Late) = (Less(it.Drop), Less(it.Dashing), Less(it.Tired), Less(it.Early), Less(it.Late));
            if (input.X != 0) it.Face = Math.Sign(input.X);
            if (it.Ground) it.CanDash = true;
            bool dashed = DashSpeed > 0 && input.Dash && it.CanDash && it.Tired == 0;
            if (dashed)
            {
                double x = input.X != 0 ? input.X : input.Y != 0 ? 0 : it.Face, far = Math.Sqrt(x * x + input.Y * input.Y);
                (it.Dashing, it.Tired, it.CanDash, it.Vx, it.Vy) = (DashTime, DashTime + DashWait, false, x / far * DashSpeed, input.Y / far * DashSpeed);
            }
            if (it.Dashing > 0)
            {
                if (input.Jump) it.Early = it.Dashing + Early; // comes right after the dash
                Hit flown = World.Slide(it, dt, solid, tile, Nudge * tile);
                it.Ground = flown.Down;
                if (it.Dashing <= dt) { it.Vx = Clamp(it.Vx, Speed); it.Vy = Math.Min(0, it.Vy); }
                flown.Dashed = dashed;
                return flown;
            }
            it.Vx += Clamp(input.X * Speed - it.Vx, Accelerate * dt);
            double lower = it.Y - 0.01 * tile;
            bool dropped = input.Jump && input.Y < 0 && it.Ground && !World.Blocked(it, it.X, lower, solid, tile) && World.Landing(it, lower, it.Y, solid, tile) != null;
            if (dropped) (it.Drop, it.Ground, it.Late) = (Through, false, 0);
            // Pressed just before landing counts, and just after the edge too.
            if (input.Jump && !dropped) it.Early = Early;
            if (it.Ground) it.Late = Late;
            bool jumped = it.Early > 0 && it.Late > 0;
            if (jumped) { it.Vy = gravity * Rise; it.Early = it.Late = 0; }
            // Let go early for a small jump; fall faster than you rise.
            double pull = it.Vy < 0 ? Fall : input.Held ? 1 : 2.5, before = it.Vy, next = Math.Max(-30, before - gravity * pull * dt);
            bool stood = it.Ground && !jumped, onSlope = World.Slope(it, solid, tile) != null;
            it.Vy = (before + next) / 2; // the same height at any rate
            Hit hit = World.Slide(it, dt, solid, tile, Nudge * tile);
            if (!hit.Up && !hit.Down) it.Vy = next;
            if (stood && !hit.Down) // downhill the feet stay down
            {
                double reach = Math.Abs(it.Vx) * dt * 1.5 + 0.01 * tile;
                if ((World.Slope(it, solid, tile) ?? World.Slope(it, solid, tile, reach)) is var (floor, _) && it.Y >= floor && it.Y - floor <= reach) World.Land(it, floor, ref hit);
                else if (onSlope && World.Blocked(it, it.X, it.Y - reach, solid, tile)) World.Land(it, Math.Floor(it.Y / tile + 1e-6) * tile, ref hit);
            }
            it.Ground = hit.Down;
            (hit.Jumped, hit.Dashed) = (jumped, dashed);
            return hit;
        }
    }
}
