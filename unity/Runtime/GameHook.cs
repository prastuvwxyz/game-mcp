using UnityEngine;

namespace GameMcp
{
    /// <summary>What a game shows to game-mcp. The same contract as window.game on the web.</summary>
    public interface IGame
    {
        /// <summary>The screen now showing: "title", "play", ...</summary>
        string Scene { get; }

        /// <summary>Plain data. Public fields, arrays, lists and dictionaries are reported.</summary>
        object State { get; }

        /// <summary>The key goes down for one step. Codes are the web's: "Enter", "ArrowRight".</summary>
        void Press(string code);

        void Hold(string code, bool on);

        /// <summary>A pointer press, in Game view pixels from the top left.</summary>
        void Tap(float x, float y);

        /// <summary>Runs this many fixed steps now. Drawing follows on the next frame.</summary>
        void Step(int count);
    }

    /// <summary>Where the game meets game-mcp. Works in the Editor only.</summary>
    public static class GameHook
    {
        const string ArmedKey = "game-mcp.armed", SeedKey = "game-mcp.seed", FramesKey = "game-mcp.frames";

        /// <summary>The game now installed, or null.</summary>
        public static IGame Current { get; private set; }

        /// <summary>True when game-mcp started this session: do not move time yourself, wait for Step.</summary>
        public static bool Manual { get; private set; }

        /// <summary>The seed game-mcp asked for, else the fallback.</summary>
        public static int Seed(int fallback)
        {
#if UNITY_EDITOR
            if (Manual) return _seed;
#endif
            return fallback;
        }

        /// <summary>Call once the game can be driven.</summary>
        [System.Diagnostics.Conditional("UNITY_EDITOR")]
        public static void Install(IGame game) => Current = game;

#if UNITY_EDITOR
        static int _seed;

        /// <summary>
        /// game-mcp calls this right before Play Mode. SessionState survives the domain reload. It counts for one
        /// session only: if game-mcp dies, the next time you press Play the game runs as usual.
        /// </summary>
        public static void Arm(int seed, bool frames = false)
        {
            UnityEditor.SessionState.SetBool(FramesKey, frames);
            UnityEditor.SessionState.SetBool(ArmedKey, true);
            UnityEditor.SessionState.SetInt(SeedKey, seed);
        }

        /// <summary>Takes Arm back, for when Play Mode did not start.</summary>
        public static void Disarm() => UnityEditor.SessionState.EraseBool(ArmedKey);

        // Before any scene loads, and also when the project turns domain reload off and statics outlive a session.
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
        static void Begin()
        {
            Current = null;
            Motion.Forget();
            Tape.Forget();
            Manual = UnityEditor.SessionState.GetBool(ArmedKey, false);
            _seed = UnityEditor.SessionState.GetInt(SeedKey, 0);
            Disarm();
            Bot.Forget();
            if (!Manual || !UnityEditor.SessionState.GetBool(FramesKey, false)) return;
            // No hook: time is frames, and the Editor waits between them.
            Current = new FrameGame();
            Random.InitState(_seed);
            UnityEditor.EditorApplication.isPaused = true;
        }

        /// <summary>Scene, state and the paths that hold NaN or Infinity, as JSON.</summary>
        public static string Report() => StateJson.Report(Current.Scene, Current.State, Current is FrameGame
            ? "no GameHook: scene is the scene's name, state is the text on screen and the objects at the top level" : null);
#endif
    }
}
