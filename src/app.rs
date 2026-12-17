use leptos::prelude::*;
use leptos_meta::{Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::components::footer::Footer;
use crate::components::nav::Nav;
use crate::content::ABOUT;
use crate::pages::blog::{BlogPage, PostPage};
use crate::pages::home::HomePage;
use crate::pages::not_found::NotFound;
use crate::pages::projects::{ProjectPage, ProjectsPage};
use crate::pages::publications::PublicationsPage;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title text=ABOUT.name />
        <Router>
            <Nav />
            <main class="container">
                <Routes fallback=NotFound>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/projects") view=ProjectsPage />
                    <Route path=path!("/projects/:slug") view=ProjectPage />
                    <Route path=path!("/publications") view=PublicationsPage />
                    <Route path=path!("/blog") view=BlogPage />
                    <Route path=path!("/blog/:slug") view=PostPage />
                </Routes>
            </main>
            <Footer />
        </Router>
    }
}
