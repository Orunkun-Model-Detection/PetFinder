use leptos::prelude::*;
use petfinder_core::FoundationStatus;

#[component]
fn App() -> impl IntoView {
    let (status, set_status) = signal("API has not been checked.".to_string());
    let (busy, set_busy) = signal(false);
    let check_api = move |_| {
        set_busy.set(true);
        set_status.set("Checking API…".into());
        leptos::task::spawn_local(async move {
            let result = async {
                let response = gloo_net::http::Request::get("/api/v1/foundation")
                    .send()
                    .await?;
                response.json::<FoundationStatus>().await
            }
            .await;
            match result {
                Ok(info) => set_status.set(format!(
                    "API connected · version {} · database {} · payments simulated · no trained model loaded",
                    info.version, if info.database_configured { "configured" } else { "not configured" }
                )),
                Err(_) => set_status.set("API unavailable. Start petfinder-api on port 8080 and try again.".into()),
            }
            set_busy.set(false);
        });
    };
    view! {
        <main>
            <p class="eyebrow">"ORUNKUN · AI FUR GOOD"</p>
            <h1>"PetFinder"</h1>
            <p class="intro">"A Rust foundation for sustainable shelter funding, with local inference and measured operating costs."</p>
            <section aria-labelledby="foundation-title">
                <h2 id="foundation-title">"Development foundation"</h2>
                <p>"Leptos / WebAssembly · Actix Web · PostgreSQL / SQLx"</p>
                <button on:click=check_api disabled=move || busy.get()>"Check API connection"</button>
                <p role="status" aria-live="polite">{move || status.get()}</p>
            </section>
            <aside>"This is a technology starter. Fundraising, payments and model inference are not live."</aside>
            <a href="https://github.com/Orunkun-Model-Detection/PetFinder">"Project documentation →"</a>
        </main>
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("Run this frontend with: cd apps/web && trunk serve");
}
