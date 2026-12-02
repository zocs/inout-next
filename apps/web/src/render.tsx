import { renderToStaticMarkup, renderToString } from "react-dom/server";
import product from "./generated/product.json";
import App from "./app/app";

export function render() {
  return {
    // React escapes display text and attribute values at the HTML boundary.
    metadata: renderToStaticMarkup(<><title>{product.name}</title><meta name="description" content={product.description} /></>),
    app: renderToString(<App />),
  };
}
