use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="tr">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/bitirme.css"/>

        // sets the document title
        <Title text="Kriptografi Laboratuvarı"/>

        // content for this welcome page
        <Router>
            <main>
                <Routes fallback=|| "Sayfa bulunamadı.".into_view()>
                    <Route path=StaticSegment("") view=HomePage/>
                </Routes>
            </main>
        </Router>
    }
}

/// Ana sayfa: şimdilik yalnızca bir selamlama.
#[component]
fn HomePage() -> impl IntoView {
    view! {
        <h1>"Merhaba!"</h1>
        <p>"Kriptografi Laboratuvarı + Uçtan Uca Şifreli Mesajlaşma"</p>
    }
}
