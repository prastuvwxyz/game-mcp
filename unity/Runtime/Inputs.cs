#if UNITY_EDITOR
using System;
using System.Collections.Generic;
#if GAME_MCP_INPUT
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;
#endif

namespace GameMcp
{
    /// <summary>Keys and taps for a game without a hook, as the Input System would get them from real devices.</summary>
    sealed class Inputs
    {
        readonly HashSet<string> _held = new HashSet<string>(), _pressed = new HashSet<string>();
        bool _tapped;

        public void Press(string code)
        {
            _pressed.Add(code);
            Send();
        }

        public void Hold(string code, bool on)
        {
            if (on) _held.Add(code); else _held.Remove(code);
            Send();
        }

        /// <summary>After one step, what was only pressed goes up again.</summary>
        public void AfterStep()
        {
            if (_pressed.Count > 0) { _pressed.Clear(); Send(); }
            if (_tapped) { _tapped = false; Point(_at, false); }
        }

#if GAME_MCP_INPUT
        static InputSettings _ours;
        Vector2 _at;

        public void BeforeStep()
        {
            Listen();
            // Again each step: Unity resets its devices when the focus changes, and a held key must stay held.
            if (_held.Count + _pressed.Count > 0) Send();
            InputSystem.Update();
        }

        /// <summary>The Editor has no focus while an agent plays, and input must arrive all the same.</summary>
        static void Listen()
        {
            InputSettings settings = InputSystem.settings;
            if (_ours != null && settings == _ours) return;
            // A copy: the project's own settings may be an asset, and must not change.
            InputSettings copy = UnityEngine.Object.Instantiate(settings);
            copy.name = settings.name;
            copy.hideFlags = HideFlags.DontSave;
            copy.backgroundBehavior = InputSettings.BackgroundBehavior.IgnoreFocus;
            copy.editorInputBehaviorInPlayMode = InputSettings.EditorInputBehaviorInPlayMode.AllDeviceInputAlwaysGoesToGameView;
            // Without this the Input System takes a paused Editor for one that is not playing.
            copy.SetInternalFeatureFlag("RUN_PLAYER_UPDATES_IN_EDIT_MODE", true);
            // A step of a paused Editor does not read input, so BeforeStep does: exactly once a step.
            copy.updateMode = InputSettings.UpdateMode.ProcessEventsManually;
            InputSystem.settings = _ours = copy;
            UnityEditor.EditorApplication.playModeStateChanged += Restore;

            void Restore(UnityEditor.PlayModeStateChange change)
            {
                if (change != UnityEditor.PlayModeStateChange.ExitingPlayMode) return;
                UnityEditor.EditorApplication.playModeStateChanged -= Restore;
                InputSystem.settings = settings;
                UnityEngine.Object.DestroyImmediate(_ours);
            }
        }

        /// <summary>The device a player would use, switched on: Unity switches devices off when it loses focus.</summary>
        static T Ready<T>(T device) where T : InputDevice
        {
            device ??= InputSystem.AddDevice<T>();
            if (!device.enabled) InputSystem.EnableDevice(device);
            return device;
        }

        public void Tap(float x, float y)
        {
            _at = Look.FromTopLeft(x, y);
            _tapped = true;
            Point(_at, true);
        }

        static void Point(Vector2 at, bool down)
        {
            Listen();
            InputSystem.QueueStateEvent(Ready(Mouse.current), new MouseState { position = at }.WithButton(MouseButton.Left, down));
        }

        void Send()
        {
            Listen();
            var keys = new HashSet<Key>();
            foreach (string code in _held) keys.Add(KeyOf(code));
            foreach (string code in _pressed) keys.Add(KeyOf(code));
            var all = new Key[keys.Count];
            keys.CopyTo(all);
            InputSystem.QueueStateEvent(Ready(Keyboard.current), new KeyboardState(all));
        }

        /// <summary>From the web's name for a key to the Input System's.</summary>
        static Key KeyOf(string code)
        {
            string name = code;
            if (code.StartsWith("Key", StringComparison.Ordinal)) name = code.Substring(3);
            else if (code.StartsWith("Arrow", StringComparison.Ordinal)) name = code.Substring(5) + "Arrow";
            else if (code == "Equal") name = "Equals";
            else if (code.StartsWith("Control", StringComparison.Ordinal)) name = code.Substring(7) + "Ctrl";
            else
                foreach (string side in new[] { "Left", "Right" })
                    if (code == "Shift" + side || code == "Alt" + side) name = side + code.Substring(0, code.Length - side.Length);
            return Enum.TryParse(name, out Key key) ? key : throw new ArgumentException($"unknown key {code}; use a KeyboardEvent.code such as KeyW, Digit1, ArrowLeft or Space");
        }
#else
        const string Missing = "without a GameHook, keys and taps need the Input System package; add com.unity.inputsystem, or a GameHook (the old Input class cannot be driven)";
        readonly int _at = 0;
        public void BeforeStep() { }
        public void Tap(float x, float y) => throw new InvalidOperationException(Missing);
        static void Point(int at, bool down) { }
        static void Send() => throw new InvalidOperationException(Missing);
#endif
    }
}
#endif
