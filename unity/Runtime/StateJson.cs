#if UNITY_EDITOR
using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Text;

namespace GameMcp
{
    /// <summary>
    /// Writes a state as JSON. JsonUtility is not enough: it skips dictionaries and anonymous types, and
    /// writes NaN as invalid JSON. Here NaN and Infinity become null and their paths are listed.
    /// </summary>
    static class StateJson
    {
        const int MaxDepth = 8, MaxNonFinite = 20;

        public static string Report(string scene, object state, string note = null)
        {
            var nonFinite = new List<string>();
            var text = new StringBuilder("{\"scene\":");
            Write(text, scene, "", 0, nonFinite);
            text.Append(",\"state\":");
            Write(text, state, "", 0, nonFinite);
            text.Append(",\"note\":");
            Write(text, note, "", 0, nonFinite);
            text.Append(",\"nonfinite\":");
            Write(text, nonFinite.ToArray(), "", 0, nonFinite);
            return text.Append('}').ToString();
        }

        internal static string Text(object value)
        {
            var text = new StringBuilder();
            Write(text, value, "", 0, new List<string>());
            return text.ToString();
        }

        static void Write(StringBuilder text, object value, string path, int depth, List<string> nonFinite)
        {
            switch (value)
            {
                case null: text.Append("null"); return;
                case string s: Quote(text, s); return;
                case bool b: text.Append(b ? "true" : "false"); return;
                case Enum or char: Quote(text, value.ToString()); return;
                case float or double:
                    double number = Convert.ToDouble(value);
                    if (double.IsNaN(number) || double.IsInfinity(number))
                    {
                        text.Append("null");
                        if (nonFinite.Count < MaxNonFinite) nonFinite.Add(path);
                    }
                    else text.Append(((IFormattable)value).ToString("R", CultureInfo.InvariantCulture));
                    return;
            }
            Type type = value.GetType();
            if (type.IsPrimitive || value is decimal)
            {
                text.Append(((IFormattable)value).ToString(null, CultureInfo.InvariantCulture));
                return;
            }
            // A Unity object leads into the whole scene; a deep graph is a cycle more often than data.
            if (depth >= MaxDepth || value is UnityEngine.Object || value is Delegate)
            {
                Quote(text, value.ToString());
                return;
            }
            if (value is IDictionary map)
            {
                var pairs = new List<(string, object)>();
                foreach (DictionaryEntry entry in map) pairs.Add((entry.Key.ToString(), entry.Value));
                WriteObject(text, pairs, path, depth, nonFinite);
                return;
            }
            if (value is IEnumerable items)
            {
                text.Append('[');
                int index = 0;
                foreach (object item in items)
                {
                    if (index > 0) text.Append(',');
                    Write(text, item, Join(path, index.ToString()), depth + 1, nonFinite);
                    index++;
                }
                text.Append(']');
                return;
            }
            WriteObject(text, Members(type, value), path, depth, nonFinite);
        }

        // Fields only: a property can compute, or return its own type forever (Vector3.normalized).
        // Anonymous types have nothing but properties, and theirs are plain values.
        static List<(string, object)> Members(Type type, object value)
        {
            const BindingFlags Public = BindingFlags.Public | BindingFlags.Instance;
            var members = new List<(string, object)>();
            if (type.IsDefined(typeof(CompilerGeneratedAttribute), false))
                foreach (PropertyInfo property in type.GetProperties(Public))
                    members.Add((property.Name, property.GetValue(value)));
            else
                foreach (FieldInfo field in type.GetFields(Public))
                    members.Add((field.Name, field.GetValue(value)));
            return members;
        }

        static void WriteObject(StringBuilder text, List<(string name, object value)> members, string path, int depth, List<string> nonFinite)
        {
            text.Append('{');
            for (int i = 0; i < members.Count; i++)
            {
                if (i > 0) text.Append(',');
                Quote(text, members[i].name);
                text.Append(':');
                Write(text, members[i].value, Join(path, members[i].name), depth + 1, nonFinite);
            }
            text.Append('}');
        }

        static string Join(string path, string name) => path.Length == 0 ? name : path + "." + name;

        static void Quote(StringBuilder text, string value)
        {
            text.Append('"');
            foreach (char c in value)
            {
                if (c == '"' || c == '\\') text.Append('\\').Append(c);
                else if (c < ' ' || char.IsSurrogate(c)) text.Append("\\u").Append(((int)c).ToString("x4"));
                else text.Append(c);
            }
            text.Append('"');
        }
    }
}
#endif
