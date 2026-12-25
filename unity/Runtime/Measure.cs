#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Reflection;
using UnityEngine;
using UnityEngine.Profiling;

namespace GameMcp
{
    /// <summary>Plays some steps and reports time, growth and what looks wrong.</summary>
    public static class Measure
    {
        public static string Run(int steps)
        {
            Dictionary<string, object> before = Counts();
            var times = new List<double>(steps);
            var watch = new Stopwatch();
            for (int i = 0; i < steps; i++)
            {
                watch.Restart();
                GameHook.Current.Step(1);
                times.Add(watch.Elapsed.TotalMilliseconds);
            }
            Dictionary<string, object> after = Counts();
            times.Sort();
            int calls = Stat("drawCalls"), triangles = Stat("triangles");
            return StateJson.Text(new Dictionary<string, object>
            {
                ["steps"] = steps,
                ["step_ms"] = new { median = Math.Round(times[steps / 2], 3), p95 = Math.Round(times[Math.Min(steps - 1, steps * 95 / 100)], 3), max = Math.Round(times[steps - 1], 3) },
                ["draw_calls"] = calls,
                ["triangles"] = triangles,
                ["before"] = before,
                ["after"] = after,
                ["heaviest"] = Heaviest(),
                ["findings"] = Findings(before, after, steps, calls, triangles),
            });
        }

        static Dictionary<string, object> Counts() => new Dictionary<string, object>
        {
            ["objects"] = Look.Everything().Count(),
            ["meshes"] = Resources.FindObjectsOfTypeAll<Mesh>().Length,
            ["materials"] = Resources.FindObjectsOfTypeAll<Material>().Length,
            ["textures"] = Resources.FindObjectsOfTypeAll<Texture>().Length,
            ["heap_mb"] = Math.Round(Profiler.GetMonoUsedSizeLong() / 1048576.0, 1),
        };

        // UnityStats is what the Game view's Stats panel shows: the last picture drawn. It is not public API.
        static int Stat(string name)
        {
            PropertyInfo stat = typeof(UnityEditor.Editor).Assembly.GetType("UnityEditor.UnityStats")?.GetProperty(name, BindingFlags.Public | BindingFlags.Static);
            return stat == null ? -1 : Convert.ToInt32(stat.GetValue(null));
        }

        static long Triangles(Renderer r)
        {
            Mesh mesh = r is SkinnedMeshRenderer skin ? skin.sharedMesh : r.TryGetComponent(out MeshFilter filter) ? filter.sharedMesh : null;
            long count = 0;
            for (int i = 0; mesh != null && i < mesh.subMeshCount; i++) count += mesh.GetIndexCount(i) / 3;
            return count;
        }

        static IEnumerable<Renderer> Drawn() => Look.Everything().Where(it => it.activeInHierarchy).Select(it => it.GetComponent<Renderer>()).Where(r => r != null && r.enabled);

        static object Heaviest() => Drawn().GroupBy(r => r.name)
            .Select(same => new { name = same.Key, objects = same.Count(), triangles = same.Sum(Triangles) })
            .Where(it => it.triangles > 0).OrderByDescending(it => it.triangles).Take(8).ToArray();

        /// <summary>A light that does nothing, or a scene without one, is the usual reason for a black or flat picture.</summary>
        static void Light(List<string> found)
        {
            Light[] lights = Look.Everything().Where(it => it.activeInHierarchy).SelectMany(it => it.GetComponents<Light>()).Where(l => l.enabled && l.intensity > 0).ToArray();
            bool ambient = RenderSettings.ambientLight.maxColorComponent > 0.01f || RenderSettings.skybox != null;
            if (lights.Length == 0 && !ambient && Drawn().Any(r => !(r is SpriteRenderer))) found.Add("there is no light and no ambient light: lit materials are black");
            Light[] local = lights.Where(l => l.type != LightType.Directional && l.lightmapBakeType != LightmapBakeType.Baked).ToArray();
            if (local.Length > 8) found.Add($"{local.Length} realtime point and spot lights: bake those that never move");
            int shadows = local.Count(l => l.shadows != LightShadows.None);
            if (shadows > 2) found.Add($"{shadows} point and spot lights cast shadows: each draws the scene again, a point light six times");
        }

        static void Air(List<string> found)
        {
            Camera camera = Camera.main;
            if (RenderSettings.fog && camera != null)
            {
                Plane[] view = GeometryUtility.CalculateFrustumPlanes(camera);
                float[] far = Drawn().Where(r => GeometryUtility.TestPlanesAABB(view, r.bounds)).Select(r => Vector3.Distance(r.bounds.center, camera.transform.position)).ToArray();
                int hidden = far.Count(d => (RenderSettings.fogMode switch
                {
                    FogMode.Linear => (d - RenderSettings.fogStartDistance) / Mathf.Max(0.001f, RenderSettings.fogEndDistance - RenderSettings.fogStartDistance),
                    FogMode.Exponential => 1 - Mathf.Exp(-RenderSettings.fogDensity * d),
                    _ => 1 - Mathf.Exp(-Mathf.Pow(RenderSettings.fogDensity * d, 2)),
                }) > 0.95f);
                if (far.Length >= 4 && hidden > far.Length * 0.6f) found.Add($"fog hides {hidden} of the {far.Length} objects in view: move it farther away, or make it thinner");
            }
            int drops = Look.Everything().Where(it => it.activeInHierarchy).SelectMany(it => it.GetComponents<Component>()).Where(c => c != null && c.GetType().Name == "ParticleSystem").Sum(c => Change.Read(c, "particleCount", out object n) && n is int count ? count : 0);
            if (drops > 10000) found.Add($"{drops} particles moved by the CPU: use fewer around the camera, or a VFX Graph");
            if (QualitySettings.activeColorSpace == ColorSpace.Gamma) found.Add("the project uses Gamma colour: Linear gives right light and blending (Player Settings, Other Settings)");
        }

        static void Terrain(List<string> found)
        {
            foreach (Component land in Look.Everything().Where(it => it.activeInHierarchy).SelectMany(it => it.GetComponents<Component>()).Where(c => c != null && c.GetType().Name == "Terrain"))
            {
                if (Change.Read(land, "drawInstanced", out object instanced) && instanced is false) found.Add($"{land.name} has Draw Instanced off: turn it on for fewer draw calls");
                if (Change.Read(land, "heightmapPixelError", out object error) && error is float e && e < 3) found.Add($"{land.name} has a pixel error of {Look.Number(e)}: 5 or more draws fewer triangles");
                if (land.GetComponents<Component>().All(c => c == null || c.GetType().Name != "TerrainCollider")) found.Add($"{land.name} has no Terrain Collider: everything falls through it");
            }
        }

        static string[] Findings(Dictionary<string, object> before, Dictionary<string, object> after, int steps, int calls, int triangles)
        {
            var found = new List<string>();
            foreach (string kind in new[] { "objects", "meshes", "materials", "textures" })
                if ((int)after[kind] - (int)before[kind] >= 10)
                    found.Add($"{kind} grew from {before[kind]} to {after[kind]} in {steps} steps: if this never stops it is a leak ({(kind == "materials" ? "renderer.material makes a copy each time; use sharedMaterial or destroy the copy" : "destroy or pool what is gone")})");
            foreach (GameObject it in Look.Everything().Where(it => it.GetComponents<Component>().Any(c => c == null)).Take(5))
                found.Add($"{Look.Name(it)} has a missing script");
            foreach (Renderer r in Drawn().Where(r => r.sharedMaterials.Any(m => m == null || m.shader == null || m.shader.name == "Hidden/InternalErrorShader")).Take(5))
                found.Add($"{Look.Name(r.gameObject)} draws pink: its material or shader is missing");
            foreach (IGrouping<string, Renderer> same in Drawn().Where(r => r.sharedMaterials.Length > 0 && r.sharedMaterials[0] != null).GroupBy(r => r.name + r.sharedMaterials[0].shader.name))
                if (same.Count() >= 50 && same.Select(r => r.sharedMaterials[0]).Distinct().Count() > 1)
                    found.Add($"{same.Count()} objects like {same.First().name} have a material each: share one so they can be drawn together");
            if (calls > 1000) found.Add($"{calls} draw calls in a picture: aim lower for phones; share materials, or use static batching or GPU instancing");
            if (triangles > 1000000) found.Add($"{triangles} triangles in a picture: aim below 1,000,000 for phones");
            Light(found);
            Air(found);
            Terrain(found);
            int cameras = Camera.allCamerasCount;
            if (cameras == 0) found.Add("no camera is on");
            int ears = Look.Everything().Count(it => it.activeInHierarchy && it.GetComponents<Behaviour>().Any(c => c != null && c.enabled && c.GetType().Name == "AudioListener"));
            if (ears > 1) found.Add($"{ears} audio listeners are on: Unity needs exactly one");
            foreach (Texture2D t in Drawn().SelectMany(r => r.sharedMaterials).Where(m => m != null && m.HasProperty("_MainTex")).Select(m => m.mainTexture as Texture2D).Where(t => t != null).Distinct())
                if (Math.Max(t.width, t.height) > 2048) found.Add($"texture {t.name} is {t.width}x{t.height}: 2048 is enough for most");
            return found.ToArray();
        }
    }
}
#endif
