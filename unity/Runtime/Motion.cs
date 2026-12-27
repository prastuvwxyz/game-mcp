#if UNITY_EDITOR
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using UnityEngine;

namespace GameMcp
{
    /// <summary>
    /// Writes down where everything is, step by step, for `watch`. What is wrong with it is decided by the same
    /// code as on the web, so here is only what Unity knows.
    /// </summary>
    public static class Motion
    {
        const int MostPlaces = 600000; // about 60 MB

        sealed class Body
        {
            public string Kind;
            public float Size, Wide;
            public bool Solid;
            public Transform[] Feet;
        }

        static readonly Dictionary<GameObject, Body> Bodies = new Dictionary<GameObject, Body>();
        static readonly StringBuilder Steps = new StringBuilder();
        static bool _on;
        static int _places;

        public static void Start()
        {
            Forget();
            _on = true;
        }

        /// <summary>While watched, one step at a time.</summary>
        public static void Step(IGame game, int count)
        {
            if (!_on)
            {
                game.Step(count);
                return;
            }
            for (int i = 0; i < count; i++)
            {
                game.Step(1);
                Look(game);
            }
        }

        /// <summary>Writes the file and stops.</summary>
        public static void End(string file)
        {
            float? floor = null;
            foreach (KeyValuePair<GameObject, Body> it in Bodies)
                if (it.Key != null && it.Value.Size > 5 && it.Key.TryGetComponent(out Renderer drawn)) floor = Mathf.Min(floor ?? float.MaxValue, drawn.bounds.min.y);
            File.WriteAllText(file, $"{{\"floor\":{(floor is float y ? Number(y) : "null")},\"full\":{(_places >= MostPlaces ? "true" : "false")},\"steps\":[{Steps}]}}");
            Forget();
        }

        internal static void Forget()
        {
            _on = false;
            _places = 0;
            Bodies.Clear();
            Steps.Clear();
        }

        static void Look(IGame game)
        {
            if (_places >= MostPlaces) return;
            if (Steps.Length > 0) Steps.Append(',');
            // A game may draw only once a frame, and many steps are played in one. Its state tells more then.
            Steps.Append("{\"frame\":").Append(Time.frameCount).Append(",\"state\":").Append(game is FrameGame ? "null" : StateJson.Text(game.State)).Append(",\"things\":[");
            bool isFirst = true;
            foreach (GameObject it in GameMcp.Look.Everything())
            {
                if (!it.activeInHierarchy || it.transform is RectTransform || it.TryGetComponent(out Camera _) || it.TryGetComponent(out Light _)) continue;
                if (!Bodies.TryGetValue(it, out Body body)) Bodies[it] = body = Measure(it);
                Transform t = it.transform;
                if (!isFirst) Steps.Append(',');
                isFirst = false;
                _places++;
                Steps.Append("{\"key\":").Append(Key(it)).Append(",\"parent\":").Append(t.parent == null ? "null" : Key(t.parent.gameObject))
                    .Append(",\"name\":").Append(StateJson.Text(GameMcp.Look.Name(it))).Append(",\"kind\":").Append(StateJson.Text(body.Kind))
                    .Append(",\"size\":").Append(Number(body.Size)).Append(",\"wide\":").Append(Number(body.Wide)).Append(",\"solid\":").Append(body.Solid ? "true" : "false");
                Place(t.position);
                Quaternion q = t.localRotation;
                Steps.Append($",\"turn\":[{Number(q.x)},{Number(q.y)},{Number(q.z)},{Number(q.w)}]");
                if (body.Feet.Length > 1)
                {
                    Steps.Append(",\"feet\":[");
                    for (int i = 0; i < body.Feet.Length; i++)
                    {
                        Steps.Append(i > 0 ? ",{\"i\":0" : "{\"i\":0");
                        Place(body.Feet[i].position);
                        Steps.Append('}');
                    }
                    Steps.Append(']');
                }
                Steps.Append('}');
            }
            Steps.Append("]}");
        }

        static void Place(Vector3 at) => Steps.Append(",\"x\":").Append(Number(at.x)).Append(",\"y\":").Append(Number(at.y)).Append(",\"z\":").Append(Number(at.z));

        static string Key(GameObject it) => GameMcp.Look.Name(it).Split(' ')[0].Substring(1);

        /// <summary>How large it is with all its parts, when it is seen first.</summary>
        static Body Measure(GameObject it)
        {
            Bounds? all = null;
            foreach (Renderer one in it.GetComponentsInChildren<Renderer>())
            {
                if (one.GetType().Name == "ParticleSystemRenderer") continue; // by name: not every project has particles
                if (all is Bounds sum) { sum.Encapsulate(one.bounds); all = sum; }
                else all = one.bounds;
            }
            Vector3 s = all?.size ?? Vector3.zero;
            float size = Mathf.Max(s.x, s.y, s.z);
            // Unity numbers its copies: "Bullet(Clone)", "Crate (3)".
            string kind = Regex.Replace(it.name.Replace("(Clone)", ""), @"[-_ .:#(]*\d+\)?$", "");
            bool IsFoot(Transform t) => Regex.IsMatch(t.name, "foot|ankle", RegexOptions.IgnoreCase) && !Regex.IsMatch(t.name, "ik|pole|ctrl|control|target|end$", RegexOptions.IgnoreCase);
            Transform[] feet = it.TryGetComponent(out Animator _) ? it.GetComponentsInChildren<Transform>().Where(t => IsFoot(t) && !IsFoot(t.parent)).ToArray() : new Transform[0];
            return new Body { Kind = kind, Size = size, Wide = Mathf.Min(s.x, s.z), Solid = size > 0 && Mathf.Min(s.x, s.y, s.z) > size * 0.1f, Feet = feet };
        }

        static string Number(float value) => float.IsNaN(value) || float.IsInfinity(value) ? "null" : value.ToString("R", System.Globalization.CultureInfo.InvariantCulture);
    }
}
#endif
