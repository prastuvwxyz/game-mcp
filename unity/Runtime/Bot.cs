#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.Linq;

namespace GameMcp
{
    /// <summary>Lets code play: it looks at the state every few steps and says which keys are down.</summary>
    public static class Bot
    {
        const double Turn = 2; // seconds of real time in one call, so a slow game does not run into the time limit

        static readonly Dictionary<string, object> Memory = new Dictionary<string, object>();
        static readonly HashSet<string> Down = new HashSet<string>();
        static string _scene;

        /// <summary>Plays until the scene is another one, or for this many steps. Call again until `done`.</summary>
        public static object Play(Func<object, string, Dictionary<string, object>, IEnumerable<string>> think, int steps, int every, bool first, Func<List<string>, List<string>> player = null)
        {
            IGame game = GameHook.Current;
            if (first) { _scene = game.Scene; Calm(); }
            var watch = System.Diagnostics.Stopwatch.StartNew();
            int played = 0;
            bool done = false;
            try
            {
                while (!done && watch.Elapsed.TotalSeconds < Turn)
                {
                    List<string> keys = (think(game.State, game.Scene, Memory) ?? Array.Empty<string>()).ToList();
                    Press(game, player == null ? keys : player(keys));
                    int now = Math.Min(every, steps - played);
                    Motion.Step(game, now);
                    played += now;
                    done = played >= steps || game.Scene != _scene;
                }
            }
            catch
            {
                Press(game, new List<string>());
                throw;
            }
            if (done) Press(game, new List<string>());
            return new { played, done };
        }

        internal static void Forget()
        {
            Memory.Clear();
            Down.Clear();
            Known.Clear();
            Calm();
            _luck = unchecked((uint)GameHook.Seed(1) * 0x9e3779b1u);
        }

        // A person who plays carelessly, as on the web: sees what the bot sees 0.3 s later, and at one change in
        // five goes on with the old keys for half a second.
        static readonly Queue<List<string>> Seen = new Queue<List<string>>();
        static List<string> _did = new List<string>();
        static int _slips;
        static uint _luck;

        static void Calm()
        {
            Seen.Clear();
            _did = new List<string>();
            _slips = 0;
        }

        public static List<string> Late(List<string> keys)
        {
            Seen.Enqueue(keys);
            if (Seen.Count <= 3) return _did;
            List<string> now = Seen.Dequeue();
            if (_slips > 0) { _slips--; return _did; }
            if (!now.SequenceEqual(_did))
            {
                _luck = unchecked(_luck * 1664525u + 1013904223u);
                if (_luck / 4294967296.0 < 0.2) { _slips = 4; return _did; }
            }
            return _did = now;
        }

        // A person who presses anything: only which keys there are comes from the bot. One of them for a tenth to
        // half a second, let go, the next.
        static readonly List<string> Known = new List<string>();

        public static List<string> Any(List<string> keys)
        {
            Known.AddRange(keys.Except(Known).ToList());
            if (_slips > 0) { _slips--; return _did; }
            _luck = unchecked(_luck * 1664525u + 1013904223u);
            bool isDown = _did.Count > 0;
            _slips = isDown ? 0 : (int)((_luck >> 8) % 5);
            return _did = isDown ? new List<string>() : Known.Skip((int)(_luck / 4294967296.0 * Known.Count)).Take(1).ToList();
        }

        static void Press(IGame game, List<string> keys)
        {
            if (!keys.All(key => !string.IsNullOrEmpty(key) && key.All(char.IsLetterOrDigit)))
                throw new ArgumentException("the bot must return key codes such as new[] { \"ArrowRight\" }, or null");
            foreach (string key in Down.Except(keys).ToList())
            {
                Down.Remove(key);
                game.Hold(key, false);
            }
            foreach (string key in keys.Where(key => Down.Add(key)))
            {
                game.Press(key);
                game.Hold(key, true);
            }
        }
    }
}
#endif
