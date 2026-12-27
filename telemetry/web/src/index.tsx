import { render } from "@solidjs/web";
import { createRouter } from "@solidjs/router";
import "./app.css";
import { fonts } from "./chart";
import { Layout } from "./Layout";
import { Page } from "./Page";
import { PAGES } from "./views";

const Router = createRouter({
  routes: [
    ...PAGES.map(def => ({ path: def.path, component: () => <Page def={def} /> })),
    { path: "*rest", component: () => <Page def={PAGES[0]} /> },
  ],
});

// The fonts first, so no text is ever measured or drawn in another.
fonts().finally(() => render(() => <Router>{props => <Layout>{props.children}</Layout>}</Router>, document.getElementById("app")!));
