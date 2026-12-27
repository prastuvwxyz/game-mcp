#if UNITY_EDITOR && GAME_MCP_GUI
using System;
using System.Collections.Generic;
using System.IO;
using UnityEngine;

namespace GameMcp
{
    /// <summary>
    /// Lets a person play and writes down which key came in which step. The game takes its keys and its time from
    /// here, just as it does from game-mcp, so the same tape gives the same game.
    /// </summary>
    public sealed class Recorder : MonoBehaviour
    {
        const string RecordKey = "game-mcp.record";
        const int CheckEvery = 60;

        static Recorder _one;
        readonly List<string> _events = new List<string>(), _checks = new List<string>();
        readonly List<int> _marks = new List<int>();
        readonly HashSet<string> _down = new HashSet<string>();
        int _steps, _seed;
        float _owed, _waited;
        bool _done;
        string _says = "";

        /// <summary>The next Play Mode is a recording.</summary>
        public static void Arm(int seed)
        {
            GameHook.Arm(seed);
            UnityEditor.SessionState.SetBool(RecordKey, true);
        }

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
        static void Begin()
        {
            _one = null;
            bool isAsked = UnityEditor.SessionState.GetBool(RecordKey, false);
            UnityEditor.SessionState.EraseBool(RecordKey);
            if (!isAsked || !GameHook.Manual) return;
            var it = new GameObject("game-mcp recorder") { hideFlags = HideFlags.HideAndDontSave };
            _one = it.AddComponent<Recorder>();
            _one._seed = GameHook.Seed(1);
            Application.runInBackground = true;
            _one.Say("recording; stop Play Mode to save");
            UnityEditor.EditorApplication.playModeStateChanged += Leave;
        }

        /// <summary>Who stops has finished too: nothing they did may be lost.</summary>
        static void Leave(UnityEditor.PlayModeStateChange change)
        {
            if (change != UnityEditor.PlayModeStateChange.ExitingPlayMode) return;
            UnityEditor.EditorApplication.playModeStateChanged -= Leave;
            if (_one != null && _one._events.Count > 0) Finish();
        }

        void Update()
        {
            IGame game = GameHook.Current;
            if (_done) return;
            if (game == null)
            {
                _waited += Time.unscaledDeltaTime;
                if (_waited > 5) Say("this game has no GameHook, so it cannot be recorded (game-mcp guide hook)");
                return;
            }
            // A stall never fast-forwards the game.
            _owed = Mathf.Min(_owed + Time.unscaledDeltaTime, 0.1f);
            for (; _owed >= 1f / 60f; _owed -= 1f / 60f)
            {
                game.Step(1);
                _steps++;
                if (_steps % CheckEvery == 0) _checks.Add($"[{_steps},{Tape.Now(game)},[]]");
            }
        }

        /// <summary>A key by its web name goes down or up.</summary>
        public static void Key(string code, bool down)
        {
            IGame game = GameHook.Current;
            if (_one == null || _one._done || game == null || (down ? !_one._down.Add(code) : !_one._down.Remove(code))) return;
            _one._events.Add($"[{_one._steps},\"{(down ? "keydown" : "keyup")}\",\"{code}\",null]");
            Tape.Key(game, code, down);
        }

        /// <summary>In pixels of the Game view, from the top left.</summary>
        public static void Tap(float x, float y)
        {
            IGame game = GameHook.Current;
            if (_one == null || _one._done || game == null) return;
            _one._events.Add($"[{_one._steps},\"tap\",\"\",{StateJson.Text(new[] { x, y })}]");
            game.Tap(x, y);
        }

        /// <summary>A bug was seen just now.</summary>
        public static void Mark()
        {
            if (_one == null || _one._done) return;
            _one._marks.Add(_one._steps);
            _one.Say($"bug {_one._marks.Count} marked");
        }

        /// <summary>Saves and returns the file.</summary>
        public static string Finish()
        {
            if (_one == null || _one._done) return null;
            _one._done = true;
            string folder = Path.Combine(Path.GetDirectoryName(Application.dataPath), "tapes");
            if (new DirectoryInfo(folder) is { Exists: true } there && (there.Attributes & FileAttributes.ReparsePoint) != 0) throw new IOException($"{folder} is a link to another folder");
            Directory.CreateDirectory(folder);
            string file = Path.Combine(folder, $"{DateTime.Now:yyyy-MM-dd-HHmmss}.json");
            Rect screen = Look.Screen;
            string text = $"{{\"version\":1,\"path\":\"/\",\"seed\":{unchecked((uint)_one._seed)},\"width\":{screen.width:0},\"height\":{screen.height:0},\"touch\":false,\"saves\":[],\"frames\":{_one._steps},"
                + $"\"marks\":[{string.Join(",", _one._marks)}],\"checks\":[{string.Join(",\n", _one._checks)}],\"events\":[{string.Join(",\n", _one._events)}]}}";
            // CreateNew: an older tape is never written over.
            using (var stream = new FileStream(file, FileMode.CreateNew)) using (var writer = new StreamWriter(stream)) writer.Write(text);
            string shown = $"tapes/{Path.GetFileName(file)}";
            _one.Say($"saved {shown}. When Play Mode has stopped: game-mcp play {shown} tape");
            return file;
        }

        void Say(string what)
        {
            if (_says == what) return;
            _says = what;
            Debug.Log($"game-mcp: {what}");
        }

        // The Editor sends these to the Game view, whichever input package the game itself uses.
        void OnGUI()
        {
            Event now = Event.current;
            Held("ShiftLeft", now.shift);
            Held("ControlLeft", now.control);
            Held("AltLeft", now.alt);
            if (now.isKey && now.keyCode != KeyCode.None)
            {
                bool down = now.type == EventType.KeyDown;
                if (now.keyCode == KeyCode.F8 || now.keyCode == KeyCode.F9)
                {
                    if (down && now.keyCode == KeyCode.F8) Mark();
                    if (down && now.keyCode == KeyCode.F9) Finish();
                    now.Use();
                }
                else if (Tape.CodeOf(now.keyCode) is string code) Key(code, down);
            }
            // On a Mac the F keys are often keys for music, so there are buttons too. A press on them is not the game's.
            Vector2 at = now.mousePosition;
            Matrix4x4 before = GUI.matrix;
            float large = Mathf.Max(1, Screen.height / 480f), top = Screen.height / large - 30;
            GUI.matrix = Matrix4x4.Scale(new Vector3(large, large, 1));
            if (_done) GUI.Box(new Rect(8, top, Screen.width / large - 16, 24), _says);
            else
            {
                GUI.Box(new Rect(8, top, 70, 24), $"● {_steps / 60} s");
                if (GUI.Button(new Rect(82, top, 70, 24), "Bug (F8)")) Mark();
                if (GUI.Button(new Rect(156, top, 76, 24), "Save (F9)")) Finish();
            }
            GUI.matrix = before;
            if (now.type != EventType.MouseDown || now.button != 0) return;
            Rect screen = Look.Screen;
            Tap(at.x * screen.width / Screen.width, at.y * screen.height / Screen.height);
        }

        static void Held(string code, bool down)
        {
            if (_one != null && _one._down.Contains(code) != down) Key(code, down);
        }

        void OnApplicationFocus(bool has)
        {
            // Its key-up goes to another window.
            if (!has) foreach (string code in new List<string>(_down)) Key(code, false);
        }
    }
}
#endif
