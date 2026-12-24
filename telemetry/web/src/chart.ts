// Only the parts of Chart.js the dashboard draws with, in its look.
import { BarController, BarElement, CategoryScale, Chart, Legend, LinearScale, LineController, LineElement, PointElement, ScatterController, Tooltip } from "chart.js";

Chart.register(BarController, BarElement, CategoryScale, Legend, LinearScale, LineController, LineElement, PointElement, ScatterController, Tooltip);

export const COLORS = { better: "#1597b8", worse: "#d9682b", gone: "#8b7bd8", few: "#4a6470", panel: "#06141d", line: "#16394a", hair: "#0b2430", dim: "#93b8c4", fg: "#e6fbff" };

Object.assign(Chart.defaults, { animation: false, responsive: true, maintainAspectRatio: false, color: COLORS.dim, borderColor: COLORS.hair });
Chart.defaults.font.family = '"Exo 2", sans-serif';
Chart.defaults.font.size = 13;
Object.assign(Chart.defaults.plugins.tooltip, { backgroundColor: "#0d2c3c", borderColor: "#19f0ff", borderWidth: 1, cornerRadius: 0, padding: 10, titleColor: COLORS.fg, bodyColor: COLORS.fg, animation: false });
Object.assign(Chart.defaults.plugins.legend, { align: "start" });
Object.assign(Chart.defaults.plugins.legend.labels, { boxWidth: 11, boxHeight: 11, padding: 16 });
/** Charts measure their text: the fonts first. */
export const fonts = () => Promise.all(['14px "Exo 2"', '14px "Orbitron"', '14px "Share Tech Mono"', '20px "Symbols"'].map(f => document.fonts.load(f)));

export { Chart };
