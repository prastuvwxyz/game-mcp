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
        public static object Play(Func<object, string, Dictionary<string, object>, IEnumerable<string>> think, int steps, int every, bool first)
        {
            IGame game = GameHook.Current;
            if (first) _scene = game.Scene;
            var watch = System.Diagnostics.Stopwatch.StartNew();
            int played = 0;
            bool done = false;
            try
            {
                while (!done && watch.Elapsed.TotalSeconds < Turn)
                {
                    Press(game, (think(game.State, game.Scene, Memory) ?? Array.Empty<string>()).ToList());
                    int now = Math.Min(every, steps - played);
                    game.Step(now);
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
