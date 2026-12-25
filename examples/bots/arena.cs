// The same as arena.js, for examples/unity-arena.
var s = (Arena.State)state;
var hero = s.hero;
double x = 0, z = 0;
foreach (var e in s.enemies)
{
    double d = System.Math.Max(0.1, System.Math.Sqrt((hero.x - e.x) * (hero.x - e.x) + (hero.z - e.z) * (hero.z - e.z)));
    if (d < 5) { x += (hero.x - e.x) / d / d; z += (hero.z - e.z) / d / d; }
}
x -= hero.x * 0.03;
z -= hero.z * 0.03;
var keys = new System.Collections.Generic.List<string>();
if (x > .1) keys.Add("ArrowRight");
if (x < -.1) keys.Add("ArrowLeft");
if (z > .1) keys.Add("ArrowDown");
if (z < -.1) keys.Add("ArrowUp");
return keys;
