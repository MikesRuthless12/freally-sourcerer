import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { mountCursor } from "./cursor-kit/cursor.js";
import "./cursor-kit/cursor.css";

// The fleet cursor, a ring and its dot (Build 4, TASK-031A): mounted
// before the first render, so the system's arrow and hand never show,
// not even for a frame. Every cursor that means something (a splitter's
// col-resize, not-allowed, the text cursor) stays the system's.
mountCursor();

const target = document.getElementById("app");
if (!target) throw new Error("missing #app root");

const app = mount(App, { target });

export default app;
