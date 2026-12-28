// Somebody with bright eyes under a hood, 330 high, standing at 0, 0.
import { glow, mix } from './brush.js';

export function merchant(pen, time, { accent, second, night }) {
  pen.save(); pen.translate(0, Math.sin(time * 1.1) * 3);
  pen.fillStyle = mix(night, '#5a3a2a', 0.65); pen.beginPath(); pen.ellipse(70, -190, 92, 112, 0.2, 0, 7); pen.fill(); pen.fillStyle = '#7b5233'; pen.fillRect(18, -316, 96, 24); pen.strokeStyle = '#2d1c12'; pen.lineWidth = 6; pen.strokeRect(18, -316, 96, 24);
  pen.fillStyle = mix(second, '#1a1326', 0.72); pen.beginPath(); pen.moveTo(-120, 10); pen.bezierCurveTo(-120, -110, -92, -196, -46, -214); pen.bezierCurveTo(-62, -290, -20, -334, 22, -322); pen.bezierCurveTo(62, -312, 70, -262, 52, -214); pen.bezierCurveTo(100, -190, 122, -100, 128, 10); pen.fill();
  pen.fillStyle = '#07060c'; pen.beginPath(); pen.ellipse(0, -254, 36, 44, 0.08, 0, 7); pen.fill(); const shut = Math.sin(time * 0.9) > 0.985 ? 0.15 : 1; for (const a of [-14, 15]) { glow(pen, a, -256, 26, '#ffd35c', 0.9); pen.fillStyle = '#fff1ae'; pen.beginPath(); pen.ellipse(a, -256, 6, 7 * shut, 0, 0, 7); pen.fill(); }
  pen.strokeStyle = accent; pen.lineWidth = 6; pen.beginPath(); pen.moveTo(-44, -208); pen.quadraticCurveTo(4, -176, 50, -208); pen.stroke(); pen.fillStyle = accent; pen.beginPath(); pen.arc(4, -186, 10, 0, 7); pen.fill();
  pen.restore();
}
