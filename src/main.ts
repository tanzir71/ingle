import "@fontsource-variable/schibsted-grotesk";
import "@fontsource/spline-sans-mono/400.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { shell } from "./lib/shell.svelte";
import "./ui.css";

mount(App, { target: document.getElementById("app")! });
void shell.start();
