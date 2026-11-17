import { mount } from "svelte";
import Root from "./Root.svelte";
import "./app.css";
// The fleet's one EULA form (owner, 2026-11-17), after the app's own tokens.
import "./eula-kit/css/eula.css";
import { mountCursor } from "./cursor-kit/cursor.js";
import "./cursor-kit/cursor.css";

// The fleet cursor, a ring and its dot (Build 4, TASK-031A): mounted
// before the first render, so the system's arrow and hand never show,
// not even for a frame. Every cursor that means something (a splitter's
// col-resize, not-allowed, the text cursor) stays the system's.
mountCursor();

const target = document.getElementById("app");
if (!target) throw new Error("missing #app root");

const app = mount(Root, { target });

export default app;
