#if GAME_MCP_GUI
using UnityEditor;

namespace GameMcp
{
    /// <summary>For a person: play the game and keep it as a test.</summary>
    static class RecordMenu
    {
        const string Name = "game-mcp/Record a play";

        [MenuItem(Name)]
        static void Record()
        {
            // The seed only has to be the same when the tape is played.
            Recorder.Arm(1);
            EditorApplication.EnterPlaymode();
        }

        [MenuItem(Name, true)]
        static bool CanRecord() => !EditorApplication.isPlayingOrWillChangePlaymode;
    }
}
#endif
