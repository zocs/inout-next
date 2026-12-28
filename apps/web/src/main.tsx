import { hydrateRoot } from "react-dom/client";
import App from "./app/app";
import "./app/globals.css";
import "./app/material.css";

hydrateRoot(document.getElementById("app")!, <App />);
