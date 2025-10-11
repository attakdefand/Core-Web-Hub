use wasm_bindgen::prelude::*;
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq)]
enum Route {
    #[at("/")]
    Home,
    #[at("/users")]
    Users,
    #[at("/plugins")]
    Plugins,
    #[at("/flags")]
    FeatureFlags,
    #[not_found]
    #[at("/404")]
    NotFound,
}

#[derive(Properties, PartialEq)]
struct NavItemProps {
    #[prop_or_default]
    children: Children,
    href: String,
    active: bool,
}

#[function_component(NavItem)]
fn nav_item(props: &NavItemProps) -> Html {
    let classes = if props.active {
        "nav-item active"
    } else {
        "nav-item"
    };

    html! {
        <a class={classes} href={props.href.clone()}>
            { for props.children.iter() }
        </a>
    }
}

#[function_component(NavBar)]
fn nav_bar() -> Html {
    html! {
        <nav class="navbar">
            <div class="nav-brand">
                <h1>{"Core Web Admin"}</h1>
            </div>
            <div class="nav-items">
                <NavItem href="/" active=false>
                    {"Dashboard"}
                </NavItem>
                <NavItem href="/users" active=false>
                    {"Users"}
                </NavItem>
                <NavItem href="/plugins" active=false>
                    {"Plugins"}
                </NavItem>
                <NavItem href="/flags" active=false>
                    {"Feature Flags"}
                </NavItem>
            </div>
        </nav>
    }
}

#[function_component(Home)]
fn home() -> Html {
    html! {
        <div class="page">
            <h2>{"Dashboard"}</h2>
            <div class="dashboard-stats">
                <div class="stat-card">
                    <h3>{"Users"}</h3>
                    <p>{"1,234"}</p>
                </div>
                <div class="stat-card">
                    <h3>{"Plugins"}</h3>
                    <p>{"12"}</p>
                </div>
                <div class="stat-card">
                    <h3>{"Feature Flags"}</h3>
                    <p>{"8"}</p>
                </div>
            </div>
        </div>
    }
}

#[function_component(Users)]
fn users() -> Html {
    html! {
        <div class="page">
            <h2>{"User Management"}</h2>
            <div class="table-container">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>{"ID"}</th>
                            <th>{"Name"}</th>
                            <th>{"Email"}</th>
                            <th>{"Status"}</th>
                            <th>{"Actions"}</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <td>{"1"}</td>
                            <td>{"John Doe"}</td>
                            <td>{"john@example.com"}</td>
                            <td>{"Active"}</td>
                            <td>
                                <button class="btn btn-small">{"Edit"}</button>
                                <button class="btn btn-small btn-danger">{"Delete"}</button>
                            </td>
                        </tr>
                        <tr>
                            <td>{"2"}</td>
                            <td>{"Jane Smith"}</td>
                            <td>{"jane@example.com"}</td>
                            <td>{"Active"}</td>
                            <td>
                                <button class="btn btn-small">{"Edit"}</button>
                                <button class="btn btn-small btn-danger">{"Delete"}</button>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[function_component(Plugins)]
fn plugins() -> Html {
    html! {
        <div class="page">
            <h2>{"Plugin Management"}</h2>
            <div class="plugins-list">
                <div class="plugin-card">
                    <h3>{"Authentication Plugin"}</h3>
                    <p>{"Handles user authentication and authorization"}</p>
                    <div class="plugin-status">
                        <span class="status-badge status-active">{"Active"}</span>
                    </div>
                    <div class="plugin-actions">
                        <button class="btn btn-small">{"Configure"}</button>
                        <button class="btn btn-small btn-danger">{"Disable"}</button>
                    </div>
                </div>
                <div class="plugin-card">
                    <h3>{"Logging Plugin"}</h3>
                    <p>{"Provides advanced logging capabilities"}</p>
                    <div class="plugin-status">
                        <span class="status-badge status-inactive">{"Inactive"}</span>
                    </div>
                    <div class="plugin-actions">
                        <button class="btn btn-small">{"Configure"}</button>
                        <button class="btn btn-small">{"Enable"}</button>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[function_component(FeatureFlags)]
fn feature_flags() -> Html {
    html! {
        <div class="page">
            <h2>{"Feature Flags"}</h2>
            <div class="flags-list">
                <div class="flag-item">
                    <div class="flag-info">
                        <h3>{"New Dashboard"}</h3>
                        <p>{"Enables the new admin dashboard UI"}</p>
                    </div>
                    <div class="flag-toggle">
                        <label class="switch">
                            <input type="checkbox" checked=true />
                            <span class="slider"></span>
                        </label>
                    </div>
                </div>
                <div class="flag-item">
                    <div class="flag-info">
                        <h3>{"Beta Features"}</h3>
                        <p>{"Enables beta features for testing"}</p>
                    </div>
                    <div class="flag-toggle">
                        <label class="switch">
                            <input type="checkbox" />
                            <span class="slider"></span>
                        </label>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[function_component(NotFound)]
fn not_found() -> Html {
    html! {
        <div class="page">
            <h2>{"Page Not Found"}</h2>
            <p>{"The page you're looking for doesn't exist."}</p>
        </div>
    }
}

fn switch_routes(route: Route) -> Html {
    match route {
        Route::Home => html! { <Home /> },
        Route::Users => html! { <Users /> },
        Route::Plugins => html! { <Plugins /> },
        Route::FeatureFlags => html! { <FeatureFlags /> },
        Route::NotFound => html! { <NotFound /> },
    }
}

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
            <NavBar />
            <main class="main-content">
                <Switch<Route> render={switch_routes} />
            </main>
        </BrowserRouter>
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    web_sys::console::log_1(&"admin-wasm boot".into());
    yew::Renderer::<App>::new().render();
}