#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Reflection;
using UnityEngine;

namespace GameMcp
{
    /// <summary>Reads and changes a property in the running game. Play Mode ends, and the change is gone.</summary>
    public static class Change
    {
        const BindingFlags Members = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance;

        /// <summary>`property` is "active", "position.x", "Light.intensity" or "Hero._speed": a component, then its members.</summary>
        public static string Set(string find, string property, object value)
        {
            GameObject it = Look.One(find);
            string before, after;
            if (property == "active")
            {
                before = Text(it.activeSelf);
                it.SetActive((bool)Convert(value, typeof(bool), property));
                after = Text(it.activeSelf);
            }
            else
            {
                List<string> path = property.Split('.').ToList();
                Component owner = it.GetComponents<Component>().FirstOrDefault(c => c != null && c.GetType().Name == path[0]);
                if (owner != null) path.RemoveAt(0);
                else owner = it.transform;
                // On the transform, "position" means what inspect shows: relative to the parent.
                if (owner is Transform && path.Count > 0)
                    path[0] = path[0] switch { "position" => "localPosition", "rotation" => "localEulerAngles", "scale" => "localScale", _ => path[0] };
                if (path.Count == 0) throw new ArgumentException($"{property} is a component; name a member of it");
                before = Text(Get(owner, path, property));
                Write(owner, path, 0, value, property);
                after = Text(Get(owner, path, property));
            }
            return $"{Look.Name(it)} {property}: {before} -> {after}";
        }

        /// <summary>What the Inspector would show, short.</summary>
        internal static string Describe(Component c)
        {
            var parts = new List<string>();
            if (c is Light light) parts.Add($"type {light.type}, shadows {light.shadows}, mode {light.lightmapBakeType}");
            if (c is SpriteRenderer sprite) parts.Add($"sprite {Text(sprite.sprite)}, layer {sprite.sortingLayerName} order {sprite.sortingOrder}, flip {Text(sprite.flipX)}/{Text(sprite.flipY)}");
            // Terrain and 2D physics are modules a project can leave out, so they are read by name.
            foreach (string name in new[] { "linearVelocity", "bodyType", "simulated", "heightmapPixelError", "basemapDistance", "treeDistance", "detailObjectDistance", "drawInstanced" })
                if (Read(c, name, out object read)) parts.Add($"{name} {Text(read)}");
            if (Read(c, "terrainData", out object data) && data is UnityEngine.Object land && land != null)
                foreach (string name in new[] { "size", "heightmapResolution", "alphamapResolution", "treeInstanceCount" })
                    if (Read(land, name, out object read)) parts.Add($"{name} {Text(read)}");
            if (c is Behaviour b) parts.Add($"enabled {Text(b.enabled)}");
            IEnumerable<FieldInfo> fields = c.GetType().GetFields(Members)
                .Where(f => f.DeclaringType.Assembly != typeof(Component).Assembly && (f.IsPublic || f.IsDefined(typeof(SerializeField), true) || Simple(f.FieldType)));
            foreach (FieldInfo f in fields.Take(25)) parts.Add($"{f.Name} {Text(f.GetValue(c))}");
            foreach (string name in new[] { "text", "color", "intensity", "range", "fieldOfView", "orthographic", "mass", "isKinematic", "isTrigger", "volume" })
            {
                PropertyInfo p = c.GetType().GetProperty(name, BindingFlags.Public | BindingFlags.Instance);
                if (p != null && p.CanRead) parts.Add($"{name} {Text(p.GetValue(c))}");
            }
            return string.Join(", ", parts);
        }

        internal static bool Read(object owner, string name, out object value)
        {
            PropertyInfo p = owner.GetType().GetProperty(name, BindingFlags.Public | BindingFlags.Instance);
            value = p != null && p.CanRead ? p.GetValue(owner) : null;
            return p != null;
        }

        static bool Simple(Type type) => type.IsPrimitive || type.IsEnum || type == typeof(string) || type == typeof(Vector2) || type == typeof(Vector3);

        static string Text(object value)
        {
            switch (value)
            {
                case null: return "null";
                case string s: return s.Length > 80 ? $"\"{s.Substring(0, 80)}...\"" : $"\"{s}\"";
                case bool b: return b ? "true" : "false";
                case float f: return Look.Number(f);
                case Color c: return "#" + ColorUtility.ToHtmlStringRGBA(c);
                case Vector2 v: return $"{Look.Number(v.x)},{Look.Number(v.y)}";
                case Vector3 v: return $"{Look.Number(v.x)},{Look.Number(v.y)},{Look.Number(v.z)}";
                case UnityEngine.Object o: return o == null ? "null" : $"[{o.GetType().Name} {o.name}]";
                case System.Collections.ICollection many: return $"[{many.Count} items]";
                case IFormattable plain: return plain.ToString(null, CultureInfo.InvariantCulture);
                default: return $"[{value.GetType().Name}]";
            }
        }

        static object Get(object owner, IEnumerable<string> path, string property)
        {
            foreach (string name in path)
            {
                if (owner == null) throw new ArgumentException($"{property} has a null on the way, before {name}");
                owner = Member(owner.GetType(), name, property) is FieldInfo f ? f.GetValue(owner) : ((PropertyInfo)Member(owner.GetType(), name, property)).GetValue(owner);
            }
            return owner;
        }

        // A struct such as Vector3 comes as a copy, so each level is written back into the one above.
        static object Write(object owner, List<string> path, int at, object value, string property)
        {
            MemberInfo member = Member(owner.GetType(), path[at], property);
            Type type = member is FieldInfo field ? field.FieldType : ((PropertyInfo)member).PropertyType;
            object next;
            if (at == path.Count - 1) next = Convert(value, type, property);
            else
            {
                next = Write(Get(owner, new[] { path[at] }, property) ?? throw new ArgumentException($"{path[at]} is null"), path, at + 1, value, property);
                if (!type.IsValueType) return owner;
            }
            if (member is FieldInfo f) f.SetValue(owner, next);
            else if (((PropertyInfo)member).CanWrite) ((PropertyInfo)member).SetValue(owner, next);
            else throw new ArgumentException($"{property} can only be read");
            return owner;
        }

        static MemberInfo Member(Type type, string name, string property)
        {
            for (Type t = type; t != null; t = t.BaseType)
            {
                MemberInfo found = (MemberInfo)t.GetField(name, Members) ?? t.GetProperty(name, Members);
                if (found != null) return found;
            }
            throw new ArgumentException($"{type.Name} has no {name} (in {property})");
        }

        /// <summary>From what JSON has (number, text, true, list of numbers) to what the member is.</summary>
        static object Convert(object value, Type type, string property)
        {
            if (type == typeof(Color) && value is string hex && ColorUtility.TryParseHtmlString(hex, out Color colour)) return colour;
            if (value is double[] n)
            {
                float F(int i) => (float)n[i];
                if (type == typeof(Vector2) && n.Length == 2) return new Vector2(F(0), F(1));
                if (type == typeof(Vector3) && n.Length == 3) return new Vector3(F(0), F(1), F(2));
                if (type == typeof(Vector4) && n.Length == 4) return new Vector4(F(0), F(1), F(2), F(3));
                if (type == typeof(Color) && n.Length >= 3) return new Color(F(0), F(1), F(2), n.Length > 3 ? F(3) : 1f);
            }
            if (value is string word && type.IsEnum && Enum.GetNames(type).Contains(word)) return Enum.Parse(type, word);
            if (value is string && type == typeof(string) || value is bool && type == typeof(bool)) return value;
            if (value is double number && type.IsPrimitive && type != typeof(bool) && type != typeof(char)) return System.Convert.ChangeType(number, type, CultureInfo.InvariantCulture);
            if (value == null && !type.IsValueType) return null;
            throw new ArgumentException($"{property} is a {type.Name}; {(type == typeof(Color) ? "give \"#rrggbb\"" : type == typeof(Vector3) ? "give [x, y, z]" : "the value does not fit")}");
        }
    }
}
#endif
