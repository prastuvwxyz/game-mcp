#if UNITY_EDITOR
using System.Collections.Generic;
using System.Linq;
using UnityEditor;
using UnityEngine;
using UnityEngine.SceneManagement;

namespace GameMcp
{
    /// <summary>
    /// Stands in for a game that has no hook: the Editor is paused, and Step advances it frame by frame.
    /// One step of a paused Editor lasts Time.fixedDeltaTime, so that is set to 1/60 of a second for the session.
    /// </summary>
    sealed class FrameGame : IGame
    {
        public FrameGame() => Time.fixedDeltaTime = 1f / 60f; // Play Mode's own copy; the project keeps its value

        public string Scene => SceneManager.GetActiveScene().name;

        /// <summary>The text on the screen, and where the objects at the top level are.</summary>
        public object State
        {
            get
            {
                var objects = new Dictionary<string, object>();
                foreach (GameObject it in Look.Everything().Where(it => it.transform.parent == null).Take(50))
                    if (!objects.ContainsKey(it.name)) objects[it.name] = new { it.transform.position.x, it.transform.position.y, it.transform.position.z, active = it.activeSelf };
                // UI Text and TextMesh Pro both have a `text`; neither is a package every project has.
                IEnumerable<string> texts = Look.Everything().Where(it => it.activeInHierarchy).SelectMany(it => it.GetComponents<Component>())
                    .Where(c => c != null && (c.GetType().Name == "Text" || c.GetType().Name.StartsWith("TextMesh")))
                    .Select(c => c.GetType().GetProperty("text")?.GetValue(c) as string).Where(t => !string.IsNullOrWhiteSpace(t));
                string text = string.Join(" ", texts);
                return new { text = text.Length > 500 ? text.Substring(0, 500) : text, objects };
            }
        }

        readonly Inputs _inputs = new Inputs();

        public void Press(string code) => _inputs.Press(code);
        public void Hold(string code, bool on) => _inputs.Hold(code, on);
        public void Tap(float x, float y) => _inputs.Tap(x, y);

        public void Step(int count)
        {
            for (int i = 0; i < count; i++)
            {
                _inputs.BeforeStep();
                EditorApplication.Step();
                _inputs.AfterStep();
            }
        }
    }
}
#endif
