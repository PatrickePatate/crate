import { createApp } from "vue";
import "@fontsource-variable/space-grotesk";
import "@fontsource-variable/jetbrains-mono";
import "@fontsource-variable/fraunces";
import "@fontsource-variable/dm-sans";
import "./composables/useTheme";
import App from "./App.vue";
import "./style.css";

createApp(App).mount("#app");
