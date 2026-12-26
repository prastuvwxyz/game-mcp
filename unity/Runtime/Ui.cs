#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.Linq;
using UnityEngine;
#if GAME_MCP_UGUI
using UnityEngine.EventSystems;
using UnityEngine.UI;
#endif

namespace GameMcp
{
    /// <summary>What a person sees and presses on the screen: the buttons, fields and words of Unity UI.</summary>
    public static class Ui
    {
#if GAME_MCP_UGUI
        /// <summary>In pixels of the Game view. Smaller is hard to hit with a mouse.</summary>
        const float Smallest = 24;
        const int MostFound = 20;

        static IEnumerable<T> Seen<T>() where T : Component => Look.Everything().Where(it => it.activeInHierarchy).SelectMany(it => it.GetComponents<T>())
            .Where(it => !(it is Behaviour b) || b.isActiveAndEnabled).Where(it => it.GetComponentInParent<Canvas>() != null && Alpha(it) > 0.01f);

        static float Alpha(Component it) => it.GetComponentsInParent<CanvasGroup>().Aggregate(1f, (all, group) => all * group.alpha);

        /// <summary>Text and TextMesh Pro both have a `text`.</summary>
        static string Words(Component it) => it.GetComponentsInChildren<Graphic>().Select(Own).FirstOrDefault(text => text.Length > 0) ?? "";
        static string Own(Graphic it) => (it.GetType().GetProperty("text")?.GetValue(it) as string ?? "").Trim();

        static string Called(Component it)
        {
            string words = Words(it);
            return $"{Look.Name(it.gameObject)}{(words.Length > 0 ? $" \"{(words.Length > 40 ? words.Substring(0, 40) : words)}\"" : "")}";
        }

        static Camera CameraOf(Component it)
        {
            Canvas canvas = it.GetComponentInParent<Canvas>().rootCanvas;
            return canvas.renderMode == RenderMode.ScreenSpaceOverlay ? null : canvas.worldCamera;
        }

        /// <summary>What a pointer at this place meets first.</summary>
        static Graphic Top(Vector2 fromTopLeft)
        {
            Vector2 at = Look.FromTopLeft(fromTopLeft.x, fromTopLeft.y);
            return Seen<Graphic>().Where(it => it.raycastTarget && it.GetComponentsInParent<CanvasGroup>().All(group => group.blocksRaycasts) && RectTransformUtility.RectangleContainsScreenPoint(it.rectTransform, at, CameraOf(it)))
                .OrderByDescending(it => CameraOf(it) == null).ThenByDescending(it => it.canvas.sortingOrder).ThenByDescending(it => it.depth).FirstOrDefault();
        }

        /// <summary>The thing on top of a button, or null when the button itself is hit.</summary>
        static Component Cover(Selectable it, Rect box)
        {
            Graphic top = Top(box.center);
            if (top == null || top.transform.IsChildOf(it.transform)) return null;
            return (Component)top.GetComponentInParent<Selectable>() ?? top;
        }

        /// <summary>Presses the button with these words, or with this #id. Fails where a person would fail too.</summary>
        public static void Click(string words)
        {
            Canvas.ForceUpdateCanvases();
            List<Selectable> all = Seen<Selectable>().ToList();
            List<Selectable> found = words.StartsWith("#")
                ? all.Where(it => Look.Name(it.gameObject).Split(' ')[0] == words).ToList()
                : all.Where(it => string.Equals(Words(it), words, StringComparison.OrdinalIgnoreCase) || it.name == words).ToList();
            if (found.Count == 0 && !words.StartsWith("#")) found = all.Where(it => Words(it).IndexOf(words, StringComparison.OrdinalIgnoreCase) >= 0).ToList();
            if (found.Count == 0) throw new ArgumentException($"nothing on the screen is called \"{words}\"; {(all.Count > 0 ? $"there is {string.Join(", ", all.Take(10).Select(Called))}" : "it has no buttons of Unity UI, so use tap:<x>,<y>")}");
            if (found.Count > 1) throw new ArgumentException($"{found.Count} things are called \"{words}\": {string.Join(", ", found.Take(5).Select(Called))}; use click:#id or tap:<x>,<y>");
            Selectable one = found[0];
            if (!one.IsInteractable()) throw new ArgumentException($"{Called(one)} is disabled");
            if (!(Look.OnScreen(one.gameObject) is Rect box) || !Look.Screen.Contains(box.center)) throw new ArgumentException($"{Called(one)} is outside the screen");
            if (Cover(one, box) is Component over) throw new ArgumentException($"{Called(one)} is covered by {Called(over)}");
            var pointer = new PointerEventData(EventSystem.current) { button = PointerEventData.InputButton.Left, position = Look.FromTopLeft(box.center.x, box.center.y), clickCount = 1 };
            GameObject target = one.gameObject;
            ExecuteEvents.Execute(target, pointer, ExecuteEvents.pointerDownHandler);
            ExecuteEvents.Execute(target, pointer, ExecuteEvents.pointerUpHandler);
            ExecuteEvents.Execute(target, pointer, ExecuteEvents.pointerClickHandler);
        }

        /// <summary>What is wrong with the buttons and words at this size of the screen.</summary>
        public static string[] Layout()
        {
            Canvas.ForceUpdateCanvases();
            List<Selectable> controls = Seen<Selectable>().ToList();
            List<Graphic> texts = Seen<Graphic>().Where(it => Own(it).Length > 0 && it.GetComponentInParent<Selectable>() == null).ToList();
            if (controls.Count + texts.Count == 0) throw new InvalidOperationException("there are no buttons or words of Unity UI: what a game draws in another way cannot be checked, look at a shot");
            var wrong = new List<string>();
            var boxes = new List<(Component it, Rect box)>();
            Rect screen = Look.Screen;
            foreach (Component it in controls.Cast<Component>().Concat(texts))
            {
                if (!(Look.OnScreen(it.gameObject) is Rect box)) continue;
                bool scrolls = it.GetComponentInParent<ScrollRect>() != null;
                var over = new List<string>();
                if (box.xMin < screen.xMin - 1) over.Add("left");
                if (box.xMax > screen.xMax + 1) over.Add("right");
                if (box.yMin < screen.yMin - 1) over.Add("top");
                if (box.yMax > screen.yMax + 1) over.Add("bottom");
                bool gone = !screen.Overlaps(box);
                if (over.Count > 0 && !scrolls) { wrong.Add($"{Called(it)} is {(gone ? "outside the screen" : "cut off")} at the {string.Join(" and ", over)}"); continue; }
                if (gone) continue;
                boxes.Add((it, box));
                if (it is Selectable control)
                {
                    if (Cover(control, box) is Component by) wrong.Add($"{Called(it)} is covered by {Called(by)}");
                    if (Mathf.Min(box.width, box.height) < Smallest) wrong.Add($"{Called(it)} is {box.width:0}x{box.height:0}: at least {Smallest} px is needed for a mouse, 44 for a finger");
                }
                foreach (Graphic text in it is Selectable ? it.GetComponentsInChildren<Graphic>().Where(one => Own(one).Length > 0) : new[] { (Graphic)it })
                    if (Overflows(text)) wrong.Add($"the words of {Called(it)} do not fit in it");
            }
            for (int i = 0; i < boxes.Count; i++)
                for (int k = i + 1; k < boxes.Count; k++)
                {
                    (Component a, Rect first) = boxes[i];
                    (Component b, Rect second) = boxes[k];
                    if (a.transform.IsChildOf(b.transform) || b.transform.IsChildOf(a.transform)) continue;
                    float w = Mathf.Min(first.xMax, second.xMax) - Mathf.Max(first.xMin, second.xMin), h = Mathf.Min(first.yMax, second.yMax) - Mathf.Max(first.yMin, second.yMin);
                    if (w > 2 && h > 2 && w * h > Mathf.Min(first.width * first.height, second.width * second.height) * 0.1f) wrong.Add($"{Called(a)} and {Called(b)} lie on top of each other");
                }
            return wrong.Take(MostFound).ToArray();
        }

        static bool Overflows(Graphic it)
        {
            if (it is Text text) return !text.resizeTextForBestFit && text.verticalOverflow == VerticalWrapMode.Truncate && text.preferredHeight > text.rectTransform.rect.height + 1;
            return it.GetType().GetProperty("isTextOverflowing")?.GetValue(it) is true;
        }
#else
        const string Missing = "click and layout need Unity UI (the package com.unity.ugui); use tap:<x>,<y>, and look at a shot";
        public static void Click(string words) => throw new InvalidOperationException(Missing);
        public static string[] Layout() => throw new InvalidOperationException(Missing);
#endif
    }
}
#endif
