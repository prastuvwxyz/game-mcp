#if UNITY_EDITOR
using System.Collections.Generic;
using System.Linq;
using UnityEditor;
using UnityEngine;

namespace GameMcp
{
    /// <summary>`look`: does the picture look right? What Unity itself can say about materials, light and textures.</summary>
    public static class Realism
    {
        const int LargeTexture = 4096;

        /// <summary>`except` holds kinds of findings that are meant so.</summary>
        public static object Check(string[] except)
        {
            var faults = new List<string>();
            var notes = new List<string>();
            void Add(List<string> to, string kind, string text) { if (!except.Contains(kind) && to.Count < 20) to.Add($"{kind}: {text}"); }

            List<GameObject> all = Look.Everything().Where(it => it.activeInHierarchy).ToList();
            foreach (GameObject it in all.Where(it => it.GetComponents<Component>().Any(c => c == null))) Add(faults, "script", $"{Look.Name(it)} has a script whose file is gone");
            List<Renderer> drawn = all.SelectMany(it => it.GetComponents<Renderer>()).Where(it => it.enabled).ToList();
            foreach (Renderer it in drawn)
            {
                if (it.TryGetComponent(out MeshFilter filter) && filter.sharedMesh == null) Add(faults, "mesh", $"{Look.Name(it.gameObject)} has no mesh");
                // Particles and trails keep a second place for a material that is often empty.
                if (it is MeshRenderer || it is SkinnedMeshRenderer)
                    if (it.sharedMaterials.Any(m => m == null || m.shader == null || m.shader.name == "Hidden/InternalErrorShader")) Add(faults, "pink", $"{Look.Name(it.gameObject)} is drawn pink: its material or shader is missing");
            }
            List<Material> materials = drawn.SelectMany(it => it.sharedMaterials).Where(m => m != null && m.shader != null).Distinct().ToList();
            var textures = new HashSet<Texture>();
            foreach (Material m in materials)
                foreach (string name in m.GetTexturePropertyNames())
                {
                    Texture texture = m.GetTexture(name);
                    if (texture == null) continue;
                    textures.Add(texture);
                    if (!(AssetImporter.GetAtPath(AssetDatabase.GetAssetPath(texture)) is TextureImporter import)) continue;
                    bool isNormal = name == "_BumpMap" || name == "_NormalMap" || name == "_DetailNormalMap", isColour = name == "_MainTex" || name == "_BaseMap" || name == "_EmissionMap";
                    if (isNormal && import.textureType != TextureImporterType.NormalMap) Add(faults, "normal", $"{texture.name} gives {m.name} its bumps, but is imported as {import.textureType}: set Texture Type to Normal map");
                    if (isColour && import.textureType == TextureImporterType.Default && !import.sRGBTexture) Add(faults, "colour", $"{texture.name} is the colour of {m.name}, but is imported without sRGB: it looks washed out");
                    if ((name == "_MetallicGlossMap" || name == "_OcclusionMap" || name == "_MaskMap") && import.sRGBTexture) Add(notes, "colour", $"{texture.name} holds numbers for {m.name}, not colours: turn sRGB off");
                }
            foreach (Texture texture in textures.Where(t => Mathf.Max(t.width, t.height) >= LargeTexture)) Add(notes, "texture", $"{texture.name} is {texture.width}x{texture.height}: does anybody see that much of it?");

            List<Light> lights = all.SelectMany(it => it.GetComponents<Light>()).Where(it => it.enabled && it.intensity > 0).ToList();
            bool isLit = materials.Any(m => m.HasProperty("_Glossiness") || m.HasProperty("_Smoothness"));
            if (QualitySettings.activeColorSpace == ColorSpace.Gamma && isLit) Add(notes, "gamma", "light is added up in Gamma colour space, so it looks harsh; Player Settings, Color Space: Linear");
            if (isLit && lights.Count > 0 && (lights.All(l => l.shadows == LightShadows.None) || QualitySettings.shadows == ShadowQuality.Disable)) Add(notes, "shadow", "no light casts a shadow, so things seem to float");
            Material metal = materials.FirstOrDefault(m => m.HasProperty("_Metallic") && m.GetFloat("_Metallic") > 0.5f);
            if (metal != null && RenderSettings.skybox == null && !all.Any(it => it.GetComponents<Component>().Any(c => c != null && c.GetType().Name == "ReflectionProbe"))) Add(notes, "reflection", $"{metal.name} is metal, but there is nothing to reflect: add a skybox or a Reflection Probe, or it looks black");
            return new { saw = $"{drawn.Count} things drawn, {materials.Count} materials, {textures.Count} textures, {lights.Count} lights", faults, notes };
        }
    }
}
#endif
