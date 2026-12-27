#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using UnityEngine;

namespace GameMcp
{
    /// <summary>Plays what a person did, each key in its own step.</summary>
    public static class Tape
    {
        const int CheckEvery = 60;

        /// <summary>One thing the person did.</summary>
        public sealed class Act
        {
            public int Step;
            public string Kind, Code;
            public float X, Y;
        }

        static readonly List<Act> Acts = new List<Act>();
        static readonly List<string> Seen = new List<string>();
        static int _next, _played;

        /// <summary>game-mcp hands over the acts, some at a time.</summary>
        public static void Add(int step, string kind, string code, float x = 0, float y = 0) => Acts.Add(new Act { Step = step, Kind = kind, Code = code, X = x, Y = y });

        public static void Step(IGame game, int count)
        {
            for (int i = 0; i < count; i++)
            {
                for (; _next < Acts.Count && Acts[_next].Step <= _played; _next++)
                {
                    Act act = Acts[_next];
                    if (act.Kind == "tap") game.Tap(act.X, act.Y);
                    else Key(game, act.Code, act.Kind == "keydown");
                }
                Motion.Step(game, 1);
                _played++;
                if (_played % CheckEvery == 0) Seen.Add($"[{_played},{Now(game)}]");
            }
        }

        /// <summary>What the game was like every second since the last time this was asked.</summary>
        public static string Take()
        {
            string all = $"[{string.Join(",", Seen)}]";
            Seen.Clear();
            return all;
        }

        internal static void Forget()
        {
            Acts.Clear();
            Seen.Clear();
            _next = _played = 0;
        }

        internal static string Now(IGame game) => $"{{\"scene\":{StateJson.Text(game.Scene)},\"state\":{StateJson.Text(game.State)}}}";

        internal static void Key(IGame game, string code, bool down)
        {
            if (down) game.Press(code);
            game.Hold(code, down);
        }

        /// <summary>From Unity's name for a key to the web's, or null.</summary>
        internal static string CodeOf(KeyCode key)
        {
            if (key >= KeyCode.A && key <= KeyCode.Z) return $"Key{key}";
            if (key >= KeyCode.Alpha0 && key <= KeyCode.Alpha9) return $"Digit{key - KeyCode.Alpha0}";
            if (key >= KeyCode.Keypad0 && key <= KeyCode.Keypad9) return $"Numpad{key - KeyCode.Keypad0}";
            if (key >= KeyCode.F1 && key <= KeyCode.F12) return key.ToString();
            return key switch
            {
                KeyCode.UpArrow => "ArrowUp", KeyCode.DownArrow => "ArrowDown", KeyCode.LeftArrow => "ArrowLeft", KeyCode.RightArrow => "ArrowRight",
                KeyCode.Return => "Enter", KeyCode.KeypadEnter => "NumpadEnter", KeyCode.Space => "Space", KeyCode.Escape => "Escape", KeyCode.Tab => "Tab", KeyCode.Backspace => "Backspace",
                KeyCode.Minus => "Minus", KeyCode.Equals => "Equal", KeyCode.Comma => "Comma", KeyCode.Period => "Period", KeyCode.Slash => "Slash", KeyCode.Semicolon => "Semicolon",
                KeyCode.Quote => "Quote", KeyCode.LeftBracket => "BracketLeft", KeyCode.RightBracket => "BracketRight", KeyCode.Backslash => "Backslash", KeyCode.BackQuote => "Backquote",
                _ => null,
            };
        }
    }
}
#endif
