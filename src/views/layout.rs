use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct LayoutProps {
    pub title: String,
    pub active_tab: String,
    pub children: Element,
}

pub fn Layout(props: LayoutProps) -> Element {
    let portfolio_class = if props.active_tab == "portfolio" { "nav-link active" } else { "nav-link" };
    let applicants_class = if props.active_tab == "applicants" { "nav-link active" } else { "nav-link" };

    rsx! {
        html { lang: "en",
            head {
                meta { charset: "UTF-8" }
                meta { name: "viewport", content: "width=device-width, initial-scale=1.0" }
                title { "{props.title} • ZeStay Admin" }
                link { rel: "stylesheet", href: "/static/styles.css" }
                script { src: "/static/app.js", defer: true }
            }
            body {
                div { class: "app-container",
                    // Sidebar
                    div { class: "sidebar",
                        div { class: "brand-section",
                            div { class: "brand-logo", "Z" }
                            div { class: "brand-name", "ZeStay Portal" }
                        }
                        div { class: "nav-links",
                            a { href: "/admin/portfolio", class: portfolio_class,
                                span { class: "material-symbols-outlined", "domain" }
                                "Portfolio"
                            }
                            a { href: "/admin/applicants", class: applicants_class,
                                span { class: "material-symbols-outlined", "badge" }
                                "Applicants"
                            }
                        }
                        div { class: "sidebar-footer",
                            "ZeStay Management v1.0"
                        }
                    }
                    
                    // Content
                    main { class: "main-content",
                        {props.children}
                    }
                }
            }
        }
    }
}
