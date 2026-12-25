using System;
using System.Collections.Generic;

namespace Arena
{
    // The rules, the same as examples/arena/rules.js: no UnityEngine and no shared random, so a seed replays.
    public sealed class Rng // mulberry32
    {
        uint _s;
        public Rng(int seed) => _s = unchecked((uint)seed);

        public double Next()
        {
            unchecked
            {
                _s += 0x6d2b79f5;
                uint t = (_s ^ (_s >> 15)) * (_s | 1);
                t ^= t + (t ^ (t >> 7)) * (t | 61);
                return (t ^ (t >> 14)) / 4294967296.0;
            }
        }
    }

    public sealed class Hero { public double x, z, cooldown; public int hp = 5; }
    public sealed class Enemy { public double x, z; }
    public sealed class Bolt { public double x, z, dx, dz, life; }

    public sealed class State
    {
        public double time, spawnIn = 0.5;
        public int score;
        public Hero hero = new Hero();
        public List<Enemy> enemies = new List<Enemy>();
        public List<Bolt> bolts = new List<Bolt>();
    }

    public static class Rules
    {
        public const double Step = 1.0 / 60, Half = 10;
        const double HeroSpeed = 6, Reach = 5, Cooldown = 0.4;
        const double EnemySpeed = 2, EnemyTouch = 0.8, Every = 1.2, Fastest = 0.25;
        const double BoltSpeed = 14, BoltTouch = 0.6, BoltLife = 1;

        /// <summary>One fixed step. The move is -1, 0 or 1 on each axis.</summary>
        public static void Update(State s, int moveX, int moveZ, Rng rng)
        {
            Hero hero = s.hero;
            s.time += Step;

            double length = Math.Max(1, Math.Sqrt(moveX * moveX + moveZ * moveZ));
            hero.x = Clamp(hero.x + moveX / length * HeroSpeed * Step);
            hero.z = Clamp(hero.z + moveZ / length * HeroSpeed * Step);

            s.spawnIn -= Step;
            if (s.spawnIn <= 0)
            {
                s.spawnIn = Math.Max(Fastest, Every - s.time * 0.03);
                double along = rng.Next() * 2 * Half - Half;
                double side = rng.Next() < 0.5 ? -Half : Half;
                s.enemies.Add(rng.Next() < 0.5 ? new Enemy { x = side, z = along } : new Enemy { x = along, z = side });
            }

            foreach (Enemy e in s.enemies)
            {
                double distance = Math.Max(1e-9, Gap(hero.x, hero.z, e.x, e.z));
                e.x += (hero.x - e.x) / distance * EnemySpeed * Step;
                e.z += (hero.z - e.z) / distance * EnemySpeed * Step;
            }

            hero.cooldown = Math.Max(0, hero.cooldown - Step);
            Enemy target = null;
            double nearest = Reach;
            foreach (Enemy e in s.enemies)
            {
                double distance = Gap(hero.x, hero.z, e.x, e.z);
                if (distance <= nearest) { nearest = distance; target = e; }
            }
            if (target != null && hero.cooldown == 0)
            {
                double distance = Math.Max(1e-9, nearest);
                hero.cooldown = Cooldown;
                s.bolts.Add(new Bolt { x = hero.x, z = hero.z, dx = (target.x - hero.x) / distance, dz = (target.z - hero.z) / distance, life = BoltLife });
            }

            foreach (Bolt b in s.bolts)
            {
                b.x += b.dx * BoltSpeed * Step;
                b.z += b.dz * BoltSpeed * Step;
                b.life -= Step;
                int hit = s.enemies.FindIndex(e => Gap(b.x, b.z, e.x, e.z) <= BoltTouch);
                if (hit >= 0) { s.enemies.RemoveAt(hit); b.life = 0; s.score++; }
            }
            s.bolts.RemoveAll(b => b.life <= 0);
            hero.hp = Math.Max(0, hero.hp - s.enemies.RemoveAll(e => Gap(hero.x, hero.z, e.x, e.z) <= EnemyTouch));
        }

        static double Clamp(double v) => Math.Max(-Half, Math.Min(Half, v));
        static double Gap(double ax, double az, double bx, double bz) => Math.Sqrt((ax - bx) * (ax - bx) + (az - bz) * (az - bz));
    }
}
