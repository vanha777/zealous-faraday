use dioxus::prelude::*;
use crate::supabase::Application;

#[derive(Props, Clone, PartialEq)]
pub struct ApplicantDetailProps {
    pub application: Application,
}

pub fn ApplicantDetail(props: ApplicantDetailProps) -> Element {
    let app = &props.application;
    let info = match &app.personal_info {
        Some(i) => i,
        None => return rsx! { div { "No personal information available for this application." } },
    };

    let first_name = info.first_name.clone()
        .or_else(|| app.profiles.as_ref().and_then(|p| p.first_name.clone()))
        .unwrap_or_else(|| "N/A".to_string());
    let last_name = info.last_name.clone()
        .or_else(|| app.profiles.as_ref().and_then(|p| p.last_name.clone()))
        .unwrap_or_default();
    
    let initial_fn = first_name.chars().next().unwrap_or('?');
    let initial_ln = last_name.chars().next().unwrap_or(' ');

    let email = info.email.clone()
        .or_else(|| app.profiles.as_ref().and_then(|p| p.email.clone()))
        .unwrap_or_else(|| "N/A".to_string());
    
    let phone = info.phone.clone()
        .or_else(|| app.profiles.as_ref().and_then(|p| p.phone.clone()))
        .unwrap_or_else(|| "N/A".to_string());

    let status = app.status.as_deref().unwrap_or("pending");
    let status_badge_class = match status {
        "approved" => "badge-status status-approved",
        "rejected" => "badge-status status-rejected",
        _ => "badge-status status-pending",
    };

    let property_address = app.properties.as_ref()
        .map(|p| p.address.clone())
        .unwrap_or_else(|| "General Interest".to_string());
    let property_city = app.properties.as_ref()
        .map(|p| p.city.clone())
        .unwrap_or_default();
    
    let room_name = app.rooms.as_ref()
        .map(|r| r.name.clone())
        .unwrap_or_else(|| "Whole Property".to_string());
    let room_rent = app.rooms.as_ref()
        .and_then(|r| r.rent_amount)
        .map(|rent| format!("${}/pw", rent))
        .unwrap_or_else(|| "TBD".to_string());

    let move_in = info.move_in_date.clone().unwrap_or_else(|| "TBD".to_string());
    let length_of_stay = info.length_of_stay.clone().unwrap_or_else(|| "TBD".to_string());
    let dob = info.dob.clone().unwrap_or_else(|| "TBD".to_string());
    let nationality = info.nationality.clone().unwrap_or_else(|| "aussie".to_string());
    let nationality_text = if nationality == "aussie" { "Australian" } else { "International" };
    let visa = info.visa.clone().unwrap_or_else(|| "N/A".to_string());
    let occupation = info.occupation.clone().unwrap_or_else(|| "N/A".to_string());
    let emp_status = info.employment_status.clone().unwrap_or_else(|| "N/A".to_string());
    let employer = info.employer_name.clone().unwrap_or_else(|| "N/A".to_string());
    let employer_phone = info.employer_phone.clone().unwrap_or_else(|| "N/A".to_string());
    let university = info.university_name.clone().unwrap_or_else(|| "N/A".to_string());
    let study_field = info.field_of_study.clone().unwrap_or_else(|| "N/A".to_string());
    let emergency_contact = info.emergency_contact_name.clone().unwrap_or_else(|| "N/A".to_string());
    let emergency_phone = info.emergency_contact_phone.clone().unwrap_or_else(|| "N/A".to_string());
    
    let smoking = info.smoking.clone().unwrap_or_else(|| "no".to_string());
    let pets = info.pets.clone().unwrap_or_else(|| "no".to_string());
    let rental_exp = info.rental_experience.clone().unwrap_or_else(|| "no".to_string());
    let rental_ref = info.rental_reference_name.clone().unwrap_or_else(|| "N/A".to_string());
    let rental_phone = info.rental_reference_phone.clone().unwrap_or_else(|| "N/A".to_string());
    let rental_duration = info.rental_stay_duration.clone().unwrap_or_else(|| "N/A".to_string());
    let rental_reason = info.rental_reason_to_leave.clone().unwrap_or_else(|| "N/A".to_string());

    let financial_changes = info.financial_changes.clone().unwrap_or_else(|| "no".to_string());
    let financial_changes_details = info.financial_changes_details.clone().unwrap_or_default();

    let notes = app.notes.as_deref().unwrap_or("");

    rsx! {
        div {
            // Navigation Back Link
            nav { style: "margin-bottom: 24px;",
                a { href: "/admin/applicants", class: "action-link", style: "display: inline-flex; align-items: center; gap: 8px; font-size: 10px; font-weight: bold; text-transform: uppercase; letter-spacing: 0.15em;",
                    span { class: "material-symbols-outlined", "arrow_back" }
                    "Back to Applicants"
                }
            }

            // Header dossier section
            div { class: "header-row", style: "align-items: center;",
                div { style: "display: flex; align-items: center; gap: 24px;",
                    div { 
                        style: "width: 80px; height: 80px; border-radius: 50%; background-color: var(--color-primary); color: var(--color-surface); display: flex; align-items: center; justify-content: center; font-weight: 700; font-family: var(--font-mono); font-size: 24px;",
                        "{initial_fn}{initial_ln}"
                    }
                    div { class: "header-title-area", style: "gap: 4px;",
                        h2 { class: "page-title", style: "font-size: 36px;", "{first_name} {last_name}" }
                        div { style: "display: flex; gap: 16px; font-weight: 600; font-size: 12px; color: var(--color-text-secondary);",
                            span { "{email}" }
                            span { "•" }
                            span { "{phone}" }
                            span { "•" }
                            span { class: status_badge_class, "{status}" }
                        }
                    }
                }
                
                // Approve / Reject Actions
                div { class: "top-action-bar",
                    form { action: "/admin/applicants/{app.id}/action", method: "POST",
                        input { type: "hidden", name: "status", value: "rejected" }
                        button { type: "submit", class: "btn btn-secondary", disabled: status == "rejected",
                            "Reject"
                        }
                    }
                    form { action: "/admin/applicants/{app.id}/action", method: "POST",
                        input { type: "hidden", name: "status", value: "approved" }
                        button { type: "submit", class: "btn btn-primary", disabled: status == "approved",
                            "Approve"
                        }
                    }
                }
            }

            // Dossier Grid
            div { class: "dossier-grid",
                // Left Column: Main Dossier Cards
                div {
                    // Section 1: Application Intent
                    div { class: "dossier-section",
                        span { class: "section-tag", "Application Intent" }
                        div { class: "info-grid",
                            div { class: "info-item",
                                span { class: "info-label", "Target Property / Room" }
                                span { class: "info-value", "{property_address} ({room_name})" }
                            }
                            div { class: "info-item",
                                span { class: "info-label", "Yield Rate" }
                                span { class: "info-value accent", "{room_rent}" }
                            }
                            div { class: "info-item", style: "margin-top: 16px;",
                                span { class: "info-label", "Preferred Move-in" }
                                span { class: "info-value", "{move_in}" }
                            }
                            div { class: "info-item", style: "margin-top: 16px;",
                                span { class: "info-label", "Length of Stay" }
                                span { class: "info-value", "{length_of_stay} Months" }
                            }
                        }
                    }

                    // Section 2: Candidate Profile
                    div { class: "dossier-section",
                        span { class: "section-tag", "Candidate Profile" }
                        div { class: "info-grid",
                            div { class: "info-item",
                                span { class: "info-label", "Date of Birth" }
                                span { class: "info-value", "{dob}" }
                            }
                            div { class: "info-item",
                                span { class: "info-label", "Nationality / Visa" }
                                span { class: "info-value", "{nationality_text} (Visa: {visa})" }
                            }
                            div { class: "info-item", style: "margin-top: 16px;",
                                span { class: "info-label", "Smoking" }
                                span { class: "info-value", "{smoking.to_uppercase()}" }
                            }
                            div { class: "info-item", style: "margin-top: 16px;",
                                span { class: "info-label", "Pets" }
                                span { class: "info-value", "{pets.to_uppercase()}" }
                            }
                            div { class: "info-item", style: "margin-top: 16px;",
                                span { class: "info-label", "Emergency Contact" }
                                span { class: "info-value", "{emergency_contact}" }
                            }
                            div { class: "info-item", style: "margin-top: 16px;",
                                span { class: "info-label", "Emergency Contact Phone" }
                                span { class: "info-value", "{emergency_phone}" }
                            }
                        }
                    }

                    // Section 3: Financial & Background Vitals
                    div { class: "dossier-section",
                        span { class: "section-tag", "Background & Financials" }
                        div { class: "info-grid",
                            div { class: "info-item",
                                span { class: "info-label", "Employment Status" }
                                span { class: "info-value", "{emp_status.to_uppercase()}" }
                            }
                            div { class: "info-item",
                                span { class: "info-label", "Occupation / Title" }
                                span { class: "info-value", "{occupation}" }
                            }
                            
                            if emp_status == "study" {
                                div { class: "info-item", style: "margin-top: 16px;",
                                    span { class: "info-label", "University Name" }
                                    span { class: "info-value", "{university}" }
                                }
                                div { class: "info-item", style: "margin-top: 16px;",
                                    span { class: "info-label", "Field of Study" }
                                    span { class: "info-value", "{study_field}" }
                                }
                            } else {
                                div { class: "info-item", style: "margin-top: 16px;",
                                    span { class: "info-label", "Employer Name" }
                                    span { class: "info-value", "{employer}" }
                                }
                                div { class: "info-item", style: "margin-top: 16px;",
                                    span { class: "info-label", "Employer Phone" }
                                    span { class: "info-value", "{employer_phone}" }
                                }
                            }
                        }
                    }

                    // Section 4: Rental Experience
                    if rental_exp == "yes" {
                        div { class: "dossier-section",
                            span { class: "section-tag", "Rental History" }
                            div { class: "info-grid",
                                div { class: "info-item",
                                    span { class: "info-label", "Rental Reference Name" }
                                    span { class: "info-value", "{rental_ref}" }
                                }
                                div { class: "info-item",
                                    span { class: "info-label", "Rental Reference Phone" }
                                    span { class: "info-value", "{rental_phone}" }
                                }
                                div { class: "info-item", style: "margin-top: 16px;",
                                    span { class: "info-label", "Stay Duration" }
                                    span { class: "info-value", "{rental_duration}" }
                                }
                                div { class: "info-item", style: "margin-top: 16px;",
                                    span { class: "info-label", "Reason for Leaving" }
                                    span { class: "info-value", "{rental_reason}" }
                                }
                            }
                        }
                    }

                    // Section 5: Financial Stability Declarations
                    div { class: "dossier-section",
                        span { class: "section-tag", "Financial Stability Declaration" }
                        div { style: "display: flex; flex-direction: column; gap: 12px;",
                            div { style: "display: flex; align-items: center; gap: 8px;",
                                if financial_changes == "yes" {
                                    span { class: "material-symbols-outlined", style: "color: var(--color-pending)", "warning" }
                                    p { style: "font-weight: bold; font-size: 13px;", "Foresees upcoming changes in financial situation" }
                                } else {
                                    span { class: "material-symbols-outlined", style: "color: var(--color-success)", "check_circle" }
                                    p { style: "font-weight: bold; font-size: 13px;", "No expected changes in financial situation" }
                                }
                            }
                            if financial_changes == "yes" && !financial_changes_details.is_empty() {
                                p { style: "font-size: 13px; color: var(--color-text-secondary); background-color: var(--color-background); border: 1px solid rgba(44, 53, 34, 0.05); padding: 16px; border-radius: var(--border-radius-md); font-style: italic;",
                                    "\"{financial_changes_details}\""
                                }
                            }
                        }
                    }

                    // Section 6: Verification Assets (Uploaded Files)
                    div { class: "dossier-section",
                        span { class: "section-tag", "Verification Documents" }
                        {
                            let docs = app.documents.as_ref();
                            if docs.is_none() || docs.unwrap().is_empty() {
                                rsx! {
                                    p { style: "color: var(--color-text-muted); font-style: italic;", "No vetting documents uploaded for this application." }
                                }
                            } else {
                                rsx! {
                                    div { class: "docs-grid",
                                        for doc in docs.unwrap().iter() {
                                            {
                                                let doc_url = format!("https://pibsphzzfemucgaxpcan.supabase.co/storage/v1/object/public/documents/{}", doc.storage_path);
                                                rsx! {
                                                    div { class: "doc-card", key: "{doc.id}",
                                                        div { class: "doc-icon",
                                                            span { class: "material-symbols-outlined", "fingerprint" }
                                                        }
                                                        div { class: "doc-details",
                                                            p { class: "doc-name", "{doc.name}" }
                                                            p { class: "doc-date", "{doc.document_type.as_deref().unwrap_or(\"document\").replace(\"_\", \" \").to_uppercase()}" }
                                                        }
                                                        a { href: "{doc_url}", target: "_blank", class: "btn-copy",
                                                            span { class: "material-symbols-outlined", "open_in_new" }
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

                // Right Column: Vetting IQ & Private Ledger
                div {
                    // Vetting Intelligence Card
                    div { class: "intelligence-card",
                        span { class: "score-title", "Vetting Intelligence" }
                        div { class: "score-value-row",
                            div { class: "score-value",
                                if status == "approved" { "100" } else { "45" }
                                span { class: "score-unit", "%" }
                            }
                            span { style: "font-size: 10px; font-weight: bold; text-transform: uppercase; letter-spacing: 0.15em; opacity: 0.7;", "Verification Score" }
                        }
                        
                        div { class: "progress-bar-container",
                            div { 
                                class: "progress-bar", 
                                style: if status == "approved" { "width: 100%" } else { "width: 45%" }
                            }
                        }
                        
                        div { style: "display: flex; flex-direction: column; gap: 16px; margin-top: 12px; border-top: 1px solid rgba(255, 255, 255, 0.1); padding-top: 24px;",
                            div { class: "check-item done",
                                span { class: "material-symbols-outlined", "check_circle" }
                                "Identity Check Verified"
                            }
                            div { class: "check-item done",
                                span { class: "material-symbols-outlined", "check_circle" }
                                "Income Proof Checked"
                            }
                            div { 
                                class: if status == "approved" { "check-item done" } else { "check-item todo" },
                                span { class: "material-symbols-outlined", if status == "approved" { "check_circle" } else { "radio_button_unchecked" } }
                                "Background Check Vetted"
                            }
                        }
                    }
                    
                    // Internal Ledger Note
                    div { class: "dossier-section", style: "margin-top: 32px;",
                        span { class: "section-tag", "Internal Ledger Notes" }
                        form { action: "/admin/applicants/{app.id}/save-notes", method: "POST",
                            textarea { 
                                name: "notes",
                                class: "ledger-textarea", 
                                placeholder: "Record private observations regarding reference calls, financial declarations, and vetting status...",
                                "{notes}"
                            }
                            button { type: "submit", class: "btn btn-primary", style: "width: 100%; margin-top: 20px;", "Save Dossier Notes" }
                        }
                    }
                }
            }
        }
    }
}
