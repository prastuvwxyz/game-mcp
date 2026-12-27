#if UNITY_EDITOR
using System;
using System.Collections.Generic;
#if GAME_MCP_PHYSICS
using System.Linq;
using UnityEngine;
#endif

namespace GameMcp
{
    /// <summary>Can a walker of this size get from one object to others, over the colliders of the running scene?</summary>
    public static class Walk
    {
#if GAME_MCP_PHYSICS
        const int MaxNodes = 60000;

        sealed class Node
        {
            public Vector3 At;
            public float Cost;
            public Node From;
            public bool Done;
        }

        public static string Path(string from, string to, double radius, double height, double step)
        {
            GameObject walker = Look.One(from);
            List<GameObject> goals = Look.Search(to).Where(it => it != walker).ToList();
            if (goals.Count == 0) throw new ArgumentException($"nothing matches {to}");
            Bounds body = Box(walker);
            float r = (float)radius, tall = (float)height, climb = (float)step;
            // Finer cells find narrower ways; coarser ones reach farther. A big world gets coarser cells.
            float far = goals.Max(it => Vector3.Distance(Box(it).center, body.center));
            float cell = Mathf.Max(r, far / 100f);
            // The walker and its goals are not in their own way.
            var ignored = new HashSet<Transform>(goals.Append(walker).SelectMany(it => it.GetComponentsInChildren<Transform>()));
            bool Solid(Collider c) => !c.isTrigger && !ignored.Contains(c.transform);

            bool Stand(Vector3 near, float up, float down, out Vector3 at)
            {
                at = default;
                RaycastHit[] hits = Physics.RaycastAll(near + Vector3.up * up, Vector3.down, up + down, ~0, QueryTriggerInteraction.Ignore);
                foreach (RaycastHit hit in hits.Where(h => Solid(h.collider)).OrderBy(h => h.distance))
                {
                    at = hit.point;
                    if (hit.normal.y < 0.7f) return false; // steeper than 45 degrees
                    Vector3 low = at + Vector3.up * (climb + r), high = at + Vector3.up * Mathf.Max(climb + r, tall - r);
                    return !Physics.OverlapCapsule(low, high, r * 0.95f, ~0, QueryTriggerInteraction.Ignore).Any(Solid);
                }
                return false;
            }

            var feet = new Vector3(body.center.x, body.min.y, body.center.z);
            if (!Stand(feet, climb + 0.1f, tall, out Vector3 start)) throw new ArgumentException($"{Look.Name(walker)} does not stand on anything, or has no room there; it needs a floor with a collider");
            var nodes = new Dictionary<(int, int, int), Node>();
            var open = new SortedSet<(float, int, (int, int, int))>();
            int order = 0;
            (int, int, int) Key(int x, int z, float y) => (x, z, Mathf.RoundToInt(y / Mathf.Max(0.5f, climb)));
            var first = Key(0, 0, start.y);
            nodes[first] = new Node { At = start };
            open.Add((0, order++, first));
            int done = 0;
            while (open.Count > 0 && done < MaxNodes)
            {
                (float, int, (int x, int z, int level) id) next = open.Min;
                open.Remove(next);
                var id = next.id;
                Node here = nodes[id];
                if (here.Done) continue;
                here.Done = true;
                done++;
                for (int dx = -1; dx <= 1; dx++)
                    for (int dz = -1; dz <= 1; dz++)
                    {
                        if (dx == 0 && dz == 0) continue;
                        float long_ = cell * Mathf.Sqrt(dx * dx + dz * dz), rise = Mathf.Max(climb, long_);
                        var flat = new Vector3(start.x + (id.x + dx) * cell, here.At.y, start.z + (id.z + dz) * cell);
                        if (!Stand(flat, rise + 0.05f, rise + 0.05f, out Vector3 at)) continue;
                        // A slope is halfway up in the middle; a ledge between two large cells is not.
                        if (Mathf.Abs(at.y - here.At.y) > climb + 0.01f)
                        {
                            Vector3 middle = (here.At + at) / 2;
                            if (!Stand(middle, rise, rise, out Vector3 half) || Mathf.Abs(half.y - middle.y) > climb / 2) continue;
                        }
                        // Nothing thin between the two cells.
                        Vector3 chest = here.At + Vector3.up * (climb + r), there = at + Vector3.up * (climb + r);
                        if (Physics.SphereCastAll(chest, r * 0.9f, there - chest, Vector3.Distance(chest, there), ~0, QueryTriggerInteraction.Ignore).Any(h => Solid(h.collider))) continue;
                        var nextId = Key(id.x + dx, id.z + dz, at.y);
                        float cost = here.Cost + Vector3.Distance(here.At, at);
                        if (nodes.TryGetValue(nextId, out Node known) && known.Cost <= cost) continue;
                        nodes[nextId] = new Node { At = at, Cost = cost, From = here };
                        open.Add((cost, order++, nextId));
                    }
            }
            Node[] all = nodes.Values.Where(n => n.Done).ToArray();
            var results = goals.Select(goal =>
            {
                Bounds box = Box(goal);
                float Gap(Node n) => new Vector2(Mathf.Max(0, Mathf.Abs(n.At.x - box.center.x) - box.extents.x), Mathf.Max(0, Mathf.Abs(n.At.z - box.center.z) - box.extents.z)).magnitude;
                float Off(Node n) => Mathf.Max(0, box.min.y - n.At.y - tall, n.At.y - box.max.y - climb);
                Node best = all.Where(n => Gap(n) <= r + cell && Off(n) == 0).OrderBy(n => n.Cost).FirstOrDefault();
                bool reached = best != null;
                best ??= all.OrderBy(n => Gap(n) + Off(n)).First();
                var points = new List<Vector3>();
                for (Node n = best; n != null; n = n.From) points.Insert(0, n.At);
                return (goal, reached, best, points, left: Gap(best), off: Off(best));
            }).ToArray();
            return StateJson.Text(new Dictionary<string, object>
            {
                ["from"] = Look.Name(walker),
                ["reached"] = results.Where(it => it.reached).OrderBy(it => it.best.Cost).Take(20).Select(it => new { to = Look.Name(it.goal), length = Math.Round(it.best.Cost, 1), way = Corners(it.points) }).ToArray(),
                ["not_reached"] = results.Where(it => !it.reached).Take(20).Select(it => new { to = Look.Name(it.goal), nearest = Text(it.best.At), missing = it.off > 0 ? $"{Look.Number(it.off)} in height, {Look.Number(it.left)} to the side" : $"{Look.Number(it.left)} to the side" }).ToArray(),
                ["count"] = $"{results.Count(it => it.reached)} of {results.Length} reached",
                ["note"] = $"walking only, no jumps; cells of {Look.Number(cell)}" + (done >= MaxNodes ? $"; stopped after {MaxNodes} cells, so farther places are unknown" : ""),
            });
        }

        static Bounds Box(GameObject it)
        {
            Bounds[] all = it.GetComponentsInChildren<Renderer>().Select(x => x.bounds).Concat(it.GetComponentsInChildren<Collider>().Select(x => x.bounds)).ToArray();
            if (all.Length == 0) return new Bounds(it.transform.position, Vector3.zero);
            Bounds whole = all[0];
            foreach (Bounds one in all) whole.Encapsulate(one);
            return whole;
        }

        static string Text(Vector3 v) => $"{Look.Number(v.x)},{Look.Number(v.y)},{Look.Number(v.z)}";

        /// <summary>Only where the way turns, twelve points at most.</summary>
        static string Corners(List<Vector3> points)
        {
            List<Vector3> turns = points.Where((p, i) => i == 0 || i == points.Count - 1 || Vector3.Angle(p - points[i - 1], points[i + 1] - p) > 5f).ToList();
            int every = Mathf.CeilToInt(turns.Count / 12f);
            return string.Join(" > ", turns.Where((_, i) => i % every == 0 || i == turns.Count - 1).Select(Text));
        }
#else
        public static string Path(string from, string to, double radius, double height, double step) =>
            throw new InvalidOperationException("path needs the built-in Physics module (3D colliders); for 2D use kit/web/path.js as a pattern on your own grid");
#endif
    }
}
#endif
