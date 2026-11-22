import { mount } from "svelte";
import Splash from "./Splash.svelte";
import "./window.css";

// ⛔ No cursor kit here: the intro takes no mouse (the owner, 2026-11-22: "ensure that the mouse
// cursor doesn't change to the circle with the dot during the intro"). Its window lets the pointer
// through (`splash.rs`), so the pointer over it is the system's, whatever is beneath.

const target = document.getElementById("splash-root");
if (!target) throw new Error("missing #splash-root");

export default mount(Splash, { target });
