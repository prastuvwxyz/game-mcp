using System;
using System.Linq;
using UnityEditor;
using UnityEditor.Build.Reporting;
using UnityEditor.SceneManagement;

namespace GameMcp
{
    /// <summary>What `game-mcp app` runs through `unity build`.</summary>
    public static class AppBuild
    {
        const string Empty = "Assets/game-mcp-empty.unity";

        public static void Run()
        {
            string[] arguments = Environment.GetCommandLineArgs();
            string output = arguments[Array.IndexOf(arguments, "-buildOutput") + 1];
            string[] scenes = EditorBuildSettings.scenes.Where(scene => scene.enabled).Select(scene => scene.path).ToArray();
            // A game that makes everything from code has no scene, but Unity builds nothing without one.
            bool borrowed = scenes.Length == 0;
            if (borrowed)
            {
                EditorSceneManager.SaveScene(EditorSceneManager.NewScene(NewSceneSetup.EmptyScene), Empty);
                scenes = new[] { Empty };
            }
            try
            {
                BuildSummary made = BuildPipeline.BuildPlayer(scenes, output, BuildTarget.StandaloneOSX, BuildOptions.None).summary;
                if (made.result != BuildResult.Succeeded) throw new Exception($"the build {made.result} with {made.totalErrors} errors");
            }
            finally
            {
                if (borrowed) AssetDatabase.DeleteAsset(Empty);
            }
        }
    }
}
