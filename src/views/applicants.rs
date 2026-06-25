use dioxus::prelude::*;
use crate::supabase::Application;

#[derive(Props, Clone, PartialEq)]
pub struct ApplicantsProps {
    pub applications: Vec<Application>,
}

pub fn Applicants(props: ApplicantsProps) -> Element {
    let applications = &props.applications;

    let pending_count = applications.iter()
        .filter(|a| a.status.as_deref() == Some("pending"))
        .count();
    let total_count = applications.len();

    rsx! {
        div {
            // Header Row
            div { class: "header-row",
                div { class: "header-title-area",
                    h2 { class: "page-title", "Applicants" }
                    div { class: "stats-grid",
                        div { class: "stat-card",
                            span { class: "stat-label", "Pending Review" }
                            span { class: "stat-value accent", "{pending_count}" }
                        }
                        div { class: "stat-card",
                            span { class: "stat-label", "Total Active" }
                            span { class: "stat-value", "{total_count}" }
                        }
                    }
                }
            }

            // Applicants Table
            if applications.is_empty() {
                div { class: "empty-state",
                    span { class: "material-symbols-outlined empty-icon", "group_off" }
                    h3 { class: "empty-title", "No applicants yet" }
                    p { class: "empty-description", "Rental applications will show up here once submitted by prospective tenants." }
                }
            } else {
                div { class: "listings-table applicants-table",
                    div { class: "listings-header",
                        div { "Applicant" }
                        div { "Property" }
                        div { "Employment" }
                        div { "Status" }
                        div { style: "text-align: right", "Action" }
                    }
                    div { class: "listings-body",
                        for app in applications.iter() {
                            {
                                let info = app.personal_info.as_ref();
                                
                                let first_name = info.and_then(|i| i.first_name.clone())
                                    .or_else(|| app.profiles.as_ref().and_then(|p| p.first_name.clone()))
                                    .unwrap_or_else(|| "N/A".to_string());
                                
                                let last_name = info.and_then(|i| i.last_name.clone())
                                    .or_else(|| app.profiles.as_ref().and_then(|p| p.last_name.clone()))
                                    .unwrap_or_default();
                                
                                let initial_fn = first_name.chars().next().unwrap_or('?');
                                let initial_ln = last_name.chars().next().unwrap_or(' ');
                                
                                let property_address = app.properties.as_ref()
                                    .map(|p| p.address.clone())
                                    .unwrap_or_else(|| "General Interest".to_string());
                                let property_city = app.properties.as_ref()
                                    .map(|p| p.city.clone())
                                    .unwrap_or_default();

                                let emp_status = info.and_then(|i| i.employment_status.clone())
                                    .unwrap_or_else(|| "N/A".to_string());

                                let status_str = app.status.as_deref().unwrap_or("pending");
                                let status_badge_class = match status_str {
                                    "approved" => "badge-status status-approved",
                                    "rejected" => "badge-status status-rejected",
                                    _ => "badge-status status-pending",
                                };

                                let vetting_progress = match status_str {
                                    "approved" => 100,
                                    "rejected" => 100,
                                    _ => 45,
                                };

                                let bar_color = match status_str {
                                    "approved" => "var(--color-success)",
                                    "rejected" => "var(--color-error)",
                                    _ => "var(--color-pending)",
                                };

                                rsx! {
                                    div { class: "listing-row", key: "{app.id}",
                                        // Applicant Profile (Avatar + Name)
                                        div { style: "display: flex; align-items: center; gap: 16px;",
                                            div { 
                                                style: "width: 40px; height: 40px; border-radius: 50%; background-color: var(--color-accent-light); color: var(--color-accent); display: flex; align-items: center; justify-content: center; font-weight: 700; font-family: var(--font-mono); font-size: 13px; flex-shrink: 0;",
                                                "{initial_fn}{initial_ln}"
                                            }
                                            div {
                                                h3 { class: "listing-address", style: "font-size: 15px; margin: 0; line-height: 1.2;", "{first_name} {last_name}" }
                                                div { class: "listing-meta", style: "font-size: 9px; margin-top: 4px;", "ID: {app.id[0..8].to_uppercase()}" }
                                            }
                                        }
                                        // Property
                                        div {
                                            div { style: "font-weight: 600; font-size: 13px;", "{property_address}" }
                                            div { class: "listing-meta", style: "font-size: 9px;", "{property_city}" }
                                        }
                                        // Employment / Details
                                        div {
                                            div { style: "font-weight: 700; font-size: 13px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--color-text-secondary);", "{emp_status}" }
                                        }
                                        // Status & Vetting Bar
                                        div {
                                            div { style: "display: flex; flex-direction: column; gap: 6px; align-items: flex-start;",
                                                span { class: status_badge_class, "{status_str}" }
                                                div { style: "width: 80px; height: 4px; background-color: var(--color-surface-container); border-radius: 2px; overflow: hidden;",
                                                    div { style: "width: {vetting_progress}%; height: 100%; background-color: {bar_color};" }
                                                }
                                            }
                                        }
                                        // Action
                                        div { class: "listing-action",
                                            a { href: "/admin/applicants/{app.id}", class: "action-link",
                                                "Review"
                                                span { class: "material-symbols-outlined", "chevron_right" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
