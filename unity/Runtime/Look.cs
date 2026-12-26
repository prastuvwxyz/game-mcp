#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text;
using UnityEngine;
using UnityEngine.SceneManagement;

namespace GameMcp
{
    /// <summary>Reads the running scene as short text, and says why an object cannot be seen.</summary>
    public static class Look
    {
        // Our own small numbers: Unity's ids are long, and their type differs between versions.
        static readonly Dictionary<GameObject, int> Ids = new Dictionary<GameObject, int>();
        static readonly List<GameObject> ById = new List<GameObject>();

        public static string Inspect(string find, int depth, int limit)
        {
            if (find.Length == 0) return Tree(depth, limit);
            List<GameObject> found = Search(find);
            if (found.Count == 0) return $"nothing matches {find}";
            if (found.Count == 1) return Details(found[0]);
            var text = new StringBuilder($"{found.Count} match");
            foreach (GameObject one in found.Take(limit)) text.Append('\n').Append(Line(one));
            if (found.Count > limit) text.Append($"\n... {found.Count - limit} more");
            return text.ToString();
        }

        /// <summary>The one object that `find` names, or an error that says what to do.</summary>
        internal static GameObject One(string find)
        {
            List<GameObject> found = Search(find);
            if (found.Count == 1) return found[0];
            throw new ArgumentException(found.Count == 0 ? $"nothing matches {find}" : $"{found.Count} objects match {find}; use an #id from inspect");
        }

        internal static string Name(GameObject it) => $"#{Id(it)} {it.name}";

        internal static IEnumerable<GameObject> Everything()
        {
            foreach (GameObject root in Roots())
                foreach (Transform one in root.GetComponentsInChildren<Transform>(true))
                    yield return one.gameObject;
        }

        internal static string Number(float value) => Math.Round(value, 3).ToString(CultureInfo.InvariantCulture);

        // Screen.width is that of whichever Editor window is asking, which is not always the Game view.
        static Vector2Int ScreenSize
        {
            get
            {
                UnityEditor.PlayModeWindow.GetRenderingResolution(out uint width, out uint height);
                return new Vector2Int((int)width, (int)height);
            }
        }

        /// <summary>The Game view, from the top left.</summary>
        internal static Rect Screen => new Rect(0, 0, ScreenSize.x, ScreenSize.y);

        /// <summary>Unity counts pixels from the bottom left; screenshots and taps from the top left.</summary>
        internal static Vector2 FromTopLeft(float x, float y) => new Vector2(x, ScreenSize.y - y);

        static IEnumerable<GameObject> Roots()
        {
            for (int i = 0; i < SceneManager.sceneCount; i++)
                if (SceneManager.GetSceneAt(i).isLoaded)
                    foreach (GameObject root in SceneManager.GetSceneAt(i).GetRootGameObjects()) yield return root;
            // DontDestroyOnLoad is a scene of its own that SceneManager does not list.
            var probe = new GameObject("game-mcp probe");
            UnityEngine.Object.DontDestroyOnLoad(probe);
            GameObject[] kept = probe.scene.GetRootGameObjects();
            UnityEngine.Object.DestroyImmediate(probe);
            foreach (GameObject root in kept) if (root != null) yield return root;
        }

        static int Id(GameObject it)
        {
            if (Ids.TryGetValue(it, out int id)) return id;
            ById.Add(it);
            Ids[it] = ById.Count;
            return ById.Count;
        }

        internal static List<GameObject> Search(string find)
        {
            if (find.StartsWith("#") && int.TryParse(find.Substring(1), out int id))
                return id >= 1 && id <= ById.Count && ById[id - 1] != null ? new List<GameObject> { ById[id - 1] } : new List<GameObject>();
            bool Has(string text) => text.IndexOf(find, StringComparison.OrdinalIgnoreCase) >= 0;
            List<GameObject> found = Everything().Where(it => Has(it.name) || it.GetComponents<Component>().Any(c => c != null && Has(c.GetType().Name))).ToList();
            List<GameObject> exact = found.Where(it => it.name == find).ToList();
            return exact.Count > 0 ? exact : found;
        }

        static string Tree(int depth, int limit)
        {
            Camera camera = Camera.main;
            string seen = camera == null ? "no main camera" : $"camera {camera.name} at {Vector(camera.transform.position)}";
            var text = new StringBuilder($"{Everything().Count()} objects, {seen}, screen {ScreenSize.x}x{ScreenSize.y}\nlook: {Air()}");
            int left = limit;
            Walk(text, Roots().ToList(), 0, depth, ref left);
            if (left <= 0) text.Append($"\n... stopped at {limit} objects; give a name to find");
            return text.ToString();
        }

        /// <summary>What lies over the whole picture.</summary>
        static string Air()
        {
            string fog = !RenderSettings.fog ? "none" : RenderSettings.fogMode == FogMode.Linear
                ? $"#{ColorUtility.ToHtmlStringRGB(RenderSettings.fogColor)} from {Number(RenderSettings.fogStartDistance)} to {Number(RenderSettings.fogEndDistance)}"
                : $"#{ColorUtility.ToHtmlStringRGB(RenderSettings.fogColor)} density {Number(RenderSettings.fogDensity)}";
            string pipeline = UnityEngine.Rendering.GraphicsSettings.currentRenderPipeline == null ? "built-in" : UnityEngine.Rendering.GraphicsSettings.currentRenderPipeline.name;
            int volumes = Everything().Count(it => it.activeInHierarchy && it.GetComponents<Component>().Any(c => c != null && (c.GetType().Name == "Volume" || c.GetType().Name == "PostProcessVolume")));
            return $"skybox {(RenderSettings.skybox == null ? "none" : RenderSettings.skybox.name)}, fog {fog}, ambient {RenderSettings.ambientMode} {Number(RenderSettings.ambientIntensity)}, {QualitySettings.activeColorSpace} colour, pipeline {pipeline}, post-processing volumes {volumes}";
        }

        /// <summary>How the surface answers light, by the names of the built-in and URP shaders.</summary>
        static string Surface(Material m)
        {
            var parts = new List<string>();
            foreach (string name in new[] { "_Metallic", "_Glossiness", "_Smoothness", "_BumpScale", "_Cutoff" })
                if (m.HasProperty(name)) parts.Add($", {name.Substring(1)} {Number(m.GetFloat(name))}");
            foreach (string name in new[] { "_MainTex", "_BaseMap", "_BumpMap", "_MetallicGlossMap", "_OcclusionMap", "_EmissionMap" })
                if (m.HasProperty(name) && m.GetTexture(name) is Texture t && t != null) parts.Add($", {name.Substring(1)} {t.name} {t.width}x{t.height}");
            return string.Concat(parts);
        }

        static void Walk(StringBuilder text, List<GameObject> siblings, int level, int depth, ref int left)
        {
            var indent = new string(' ', level * 2);
            foreach (IGrouping<string, GameObject> same in siblings.GroupBy(Kind))
            {
                // Twenty bullets say no more than two.
                int shown = same.Count() > 3 ? 2 : same.Count();
                foreach (GameObject one in same.Take(shown))
                {
                    if (left-- <= 0) return;
                    text.Append('\n').Append(indent).Append(Line(one));
                    var children = one.transform.Cast<Transform>().Select(t => t.gameObject).ToList();
                    if (children.Count == 0) continue;
                    if (level < depth) Walk(text, children, level + 1, depth, ref left);
                    else text.Append($"\n{indent}  ... {one.GetComponentsInChildren<Transform>(true).Length - 1} below");
                }
                if (same.Count() > shown && left > 0) text.Append($"\n{indent}... {same.Count() - shown} more {same.First().name}");
            }
        }

        static string Kind(GameObject it) => it.name + it.activeSelf + it.transform.childCount + Components(it);

        static string Components(GameObject it) =>
            string.Join("+", it.GetComponents<Component>().Where(c => !(c is Transform) || c is RectTransform).Select(c => c == null ? "MISSING SCRIPT" : c.GetType().Name));

        static string Line(GameObject it)
        {
            string line = $"{Name(it)} [{Components(it)}] at {Vector(it.transform.localPosition)}";
            string why = string.Join("; ", Unseen(it));
            if (why.Length > 0) return $"{line} NOT SEEN: {why}";
            Rect? place = OnScreen(it);
            return place is Rect r ? $"{line} screen {Pixels(r)}" : line;
        }

        /// <summary>Every reason this object cannot be seen. Empty for one that draws nothing.</summary>
        static List<string> Unseen(GameObject it)
        {
            var why = new List<string>();
            Vector3 at = it.transform.position;
            if (!Finite(at.x) || !Finite(at.y) || !Finite(at.z)) why.Add("its position is NaN or Infinity");
            if (!it.activeInHierarchy) why.Add(it.activeSelf ? "a parent is not active" : "it is not active");
            var renderer = it.GetComponent<Renderer>();
            if (renderer == null || why.Count > 0) return why;
            if (!renderer.enabled) why.Add("its renderer is off");
            Vector3 scale = it.transform.lossyScale;
            if (scale.x == 0 || scale.y == 0 || scale.z == 0) why.Add("its scale is 0");
            var filter = it.GetComponent<MeshFilter>();
            if (filter != null && filter.sharedMesh == null) why.Add("it has no mesh");
            foreach (Material m in renderer.sharedMaterials)
            {
                if (m == null) why.Add("a material is missing (it draws pink)");
                else if (m.shader == null || m.shader.name == "Hidden/InternalErrorShader") why.Add($"the shader of {m.name} is missing or does not compile (it draws pink)");
            }
            Camera[] cameras = Camera.allCameras;
            if (cameras.Length == 0) why.Add("no camera is on");
            else if (cameras.All(c => (c.cullingMask & (1 << it.layer)) == 0)) why.Add($"no camera shows its layer {LayerMask.LayerToName(it.layer)}");
            else if (cameras.All(c => !GeometryUtility.TestPlanesAABB(GeometryUtility.CalculateFrustumPlanes(c), renderer.bounds))) why.Add("it is outside every camera's view");
            return why;
        }

        internal static Rect? OnScreen(GameObject it)
        {
#if GAME_MCP_UI
            if (it.transform is RectTransform ui)
            {
                var canvas = it.GetComponentInParent<Canvas>();
                if (canvas == null) return null;
                var corners = new Vector3[4];
                ui.GetWorldCorners(corners);
                Camera camera = canvas.renderMode == RenderMode.ScreenSpaceOverlay ? null : canvas.worldCamera;
                return Around(corners.Select(c => (Vector3)RectTransformUtility.WorldToScreenPoint(camera, c)));
            }
#endif
            var renderer = it.GetComponent<Renderer>();
            Camera main = Camera.main;
            if (renderer == null || main == null) return null;
            Bounds b = renderer.bounds;
            var points = new List<Vector3>();
            for (int i = 0; i < 8; i++)
                points.Add(main.WorldToViewportPoint(new Vector3((i & 1) == 0 ? b.min.x : b.max.x, (i & 2) == 0 ? b.min.y : b.max.y, (i & 4) == 0 ? b.min.z : b.max.z)));
            return points.All(p => p.z > 0) ? Around(points.Select(p => new Vector3(p.x * ScreenSize.x, p.y * ScreenSize.y))) : (Rect?)null;
        }

        /// <summary>From the top left, as screenshots and taps count.</summary>
        static Rect Around(IEnumerable<Vector3> points)
        {
            List<Vector3> all = points.ToList();
            return Rect.MinMaxRect(all.Min(p => p.x), ScreenSize.y - all.Max(p => p.y), all.Max(p => p.x), ScreenSize.y - all.Min(p => p.y));
        }

        static string Details(GameObject it)
        {
            Transform t = it.transform;
            var path = new List<string>();
            for (Transform up = t; up != null; up = up.parent) path.Insert(0, up.name);
            var text = new StringBuilder($"#{Id(it)} {string.Join(" / ", path)} (scene {it.scene.name}, layer {LayerMask.LayerToName(it.layer)}, tag {it.tag})");
            text.Append($"\nposition {Vector(t.localPosition)}  world {Vector(t.position)}\nrotation {Vector(t.localEulerAngles)} degrees  scale {Vector(t.localScale)}");
            List<string> why = Unseen(it);
            var renderer = it.GetComponent<Renderer>();
            if (why.Count > 0) text.Append($"\nNOT SEEN: {string.Join("; ", why)}");
            else if (OnScreen(it) is Rect r) text.Append($"\non screen at {Pixels(r)} px (another object may still cover it)");
            if (renderer != null)
            {
                text.Append($"\nsize in the world {Vector(renderer.bounds.size)}");
                foreach (Material m in renderer.sharedMaterials.Where(m => m != null))
                    text.Append($"\nmaterial {m.name}, shader {m.shader.name}{(m.HasProperty("_Color") || m.HasProperty("_BaseColor") ? $", color #{ColorUtility.ToHtmlStringRGBA(m.color)}" : "")}{Surface(m)}");
            }
            foreach (Component c in it.GetComponents<Component>())
            {
                if (c == null) text.Append("\nMISSING SCRIPT: its file was deleted or renamed");
                else if (!(c is Transform) && Change.Describe(c) is string about && about.Length > 0) text.Append($"\n{c.GetType().Name}: {about}");
            }
            if (Ground(it) is string ground) text.Append($"\n{ground}");
            if (t.childCount > 0) text.Append($"\nchildren: {string.Join(", ", t.Cast<Transform>().Take(20).Select(c => Name(c.gameObject)))}{(t.childCount > 20 ? $" and {t.childCount - 20} more" : "")}");
            return text.ToString();
        }

        /// <summary>How far its bottom is from what is right below: is it floating, or sunk in the terrain? Needs colliders.</summary>
        static string Ground(GameObject it)
        {
            var renderer = it.GetComponentInChildren<Renderer>();
            if (renderer == null || it.GetComponent<RectTransform>() != null) return null;
#if GAME_MCP_PHYSICS
            Bounds box = renderer.bounds;
            var from = new Vector3(box.center.x, box.max.y, box.center.z);
            Transform own = it.transform.root;
            RaycastHit[] hits = Physics.RaycastAll(from, Vector3.down, 1000f, ~0, QueryTriggerInteraction.Ignore);
            IEnumerable<RaycastHit> others = hits.Where(h => h.collider.transform.root != own).OrderBy(h => h.distance);
            if (!others.Any()) return null;
            RaycastHit hit = others.First();
            float gap = box.min.y - hit.point.y;
            string where = Mathf.Abs(gap) < 0.01f ? "stands on" : gap > 0 ? $"floats {Number(gap)} above" : $"sunk {Number(-gap)} into";
            return $"ground: {where} {Name(hit.collider.gameObject)}";
#else
            return null;
#endif
        }

        static bool Finite(float value) => !float.IsNaN(value) && !float.IsInfinity(value);
        static string Vector(Vector3 v) => $"{Number(v.x)},{Number(v.y)},{Number(v.z)}";
        static string Pixels(Rect r) => $"{Mathf.RoundToInt(r.center.x)},{Mathf.RoundToInt(r.center.y)} {Mathf.RoundToInt(r.width)}x{Mathf.RoundToInt(r.height)}";
    }
}
#endif
