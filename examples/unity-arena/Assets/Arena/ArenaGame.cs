using System.Collections.Generic;
using GameMcp;
using UnityEngine;

namespace Arena
{
    // The whole game, made from code when the empty scene loads: picture, input, scenes, loop and hook.
    public sealed class ArenaGame : MonoBehaviour, IGame
    {
        static readonly Dictionary<string, KeyCode> Keys = new Dictionary<string, KeyCode>
        {
            ["Enter"] = KeyCode.Return, ["ArrowLeft"] = KeyCode.LeftArrow, ["ArrowRight"] = KeyCode.RightArrow,
            ["ArrowUp"] = KeyCode.UpArrow, ["ArrowDown"] = KeyCode.DownArrow,
        };

        readonly HashSet<string> _down = new HashSet<string>(), _hit = new HashSet<string>();
        readonly List<GameObject> _enemies = new List<GameObject>(), _bolts = new List<GameObject>();
        GameObject _hero;
        string _scene = "title";
        State _state = new State();
        Rng _rng;
        float _owed;

        public string Scene => _scene;
        public object State => _state;
        public void Press(string code) => _hit.Add(code);
        public void Hold(string code, bool on) { if (on) _down.Add(code); else _down.Remove(code); }
        public void Tap(float x, float y) => _hit.Add("Tap");
        public void Step(int count) { for (int i = 0; i < count; i++) StepOnce(); }

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
        static void Boot() => new GameObject("Arena").AddComponent<ArenaGame>();

        void Awake()
        {
            foreach (Camera other in FindObjectsByType<Camera>()) Destroy(other.gameObject);
            var cam = new GameObject("Camera") { tag = "MainCamera" }.AddComponent<Camera>();
            cam.clearFlags = CameraClearFlags.SolidColor;
            cam.backgroundColor = Colour("#1c2430");
            cam.fieldOfView = 45;
            cam.transform.position = new Vector3(0, 23, -19);
            cam.transform.LookAt(new Vector3(0, 0, -1));
            RenderSettings.ambientMode = UnityEngine.Rendering.AmbientMode.Flat;
            RenderSettings.ambientLight = Colour("#8a96a8");

            Make(PrimitiveType.Cube, "#5f8f5a", new Vector3(22, 1, 22)).transform.position = new Vector3(0, -0.5f, 0);
            _hero = Make(PrimitiveType.Capsule, "#3f8cff", new Vector3(0.9f, 0.85f, 0.9f));
            GameHook.Install(this);
        }

        void Update()
        {
            if (!GameHook.Manual)
            {
                foreach (KeyValuePair<string, KeyCode> key in Keys)
                {
                    if (Input.GetKeyDown(key.Value)) Press(key.Key);
                    Hold(key.Key, Input.GetKey(key.Value));
                }
                if (Input.GetMouseButtonDown(0)) _hit.Add("Tap");
                _owed += Mathf.Min(Time.unscaledDeltaTime, 0.25f);
                for (; _owed >= Rules.Step; _owed -= (float)Rules.Step) StepOnce();
            }
            Draw();
        }

        void StepOnce()
        {
            if (_scene == "play")
            {
                Rules.Update(_state, Axis("ArrowLeft", "ArrowRight"), Axis("ArrowUp", "ArrowDown"), _rng);
                if (_state.hero.hp == 0) _scene = "over";
            }
            else if (_hit.Contains("Enter") || _hit.Contains("Tap"))
            {
                _state = new State();
                _rng = new Rng(GameHook.Seed(1));
                _scene = "play";
            }
            _hit.Clear();
        }

        int Axis(string minus, string plus) => (_down.Contains(plus) ? 1 : 0) - (_down.Contains(minus) ? 1 : 0);

        // The rules use the web's axes, where +z comes toward the camera.
        static Vector3 At(double x, double z, float y) => new Vector3((float)x, y, -(float)z);

        void Draw()
        {
            // The whole floor stays in view in a narrow window too.
            Camera.main.fieldOfView = Mathf.Max(45, Camera.HorizontalToVerticalFieldOfView(60, Camera.main.aspect));
            _hero.SetActive(_scene != "title");
            _hero.transform.position = At(_state.hero.x, _state.hero.z, 0.85f);
            Fill(_enemies, _state.enemies.Count, PrimitiveType.Cube, "#e2553d", Vector3.one * 0.9f);
            for (int i = 0; i < _state.enemies.Count; i++) _enemies[i].transform.position = At(_state.enemies[i].x, _state.enemies[i].z, 0.45f);
            Fill(_bolts, _state.bolts.Count, PrimitiveType.Sphere, "#ffe27a", Vector3.one * 0.36f);
            for (int i = 0; i < _state.bolts.Count; i++) _bolts[i].transform.position = At(_state.bolts[i].x, _state.bolts[i].z, 0.9f);
        }

        void OnGUI()
        {
            float unit = Screen.height / 36f;
            var style = new GUIStyle { fontSize = (int)unit, fontStyle = FontStyle.Bold, normal = { textColor = Color.white } };
            if (_scene != "title") GUI.Label(new Rect(unit, unit * 0.7f, 900, 90), $"HP {_state.hero.hp}   Score {_state.score}", style);
            if (_scene == "play") return;
            style.alignment = TextAnchor.MiddleCenter;
            style.fontSize = (int)(unit * 1.6f);
            GUI.Label(new Rect(0, 0, Screen.width, Screen.height), _scene == "title" ? "Arena\nEnter or tap to start" : $"Game over\nScore {_state.score}", style);
        }

        void Fill(List<GameObject> pool, int count, PrimitiveType shape, string colour, Vector3 scale)
        {
            while (pool.Count < count) pool.Add(Make(shape, colour, scale));
            for (int i = 0; i < pool.Count; i++) pool[i].SetActive(i < count);
        }

        GameObject Make(PrimitiveType shape, string colour, Vector3 scale)
        {
            GameObject made = GameObject.CreatePrimitive(shape);
            Destroy(made.GetComponent<Collider>());
            made.transform.SetParent(transform);
            made.transform.localScale = scale;
            made.GetComponent<Renderer>().material.color = Colour(colour);
            return made;
        }

        static Color Colour(string hex) => ColorUtility.TryParseHtmlString(hex, out Color colour) ? colour : Color.magenta;
    }
}
