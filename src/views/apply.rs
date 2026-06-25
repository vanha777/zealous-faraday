use dioxus::prelude::*;
use crate::supabase::{Property, Room};

#[derive(Props, Clone, PartialEq)]
pub struct ApplyProps {
    pub property: Property,
    pub room: Room,
    pub success: bool,
    pub application_id: Option<String>,
}

pub fn Apply(props: ApplyProps) -> Element {
    let prop = &props.property;
    let room = &props.room;

    // Find property image
    let hero_image = prop.documents.as_ref()
        .and_then(|docs| docs.iter().find(|d| d.document_type.as_deref() == Some("property_image")))
        .map(|d| format!("https://pibsphzzfemucgaxpcan.supabase.co/storage/v1/object/public/documents/{}", d.storage_path));

    let hero_url = hero_image.unwrap_or_else(|| "https://images.unsplash.com/photo-1512917774080-9991f1c4c750?auto=format&fit=crop&q=80".to_string());
    let rent = room.rent_amount.unwrap_or(0.0);

    if props.success {
        let app_id = props.application_id.clone().unwrap_or_else(|| "NEW-SUBMISSION".to_string());
        return rsx! {
            div {
                div { class: "apply-hero",
                    img { src: "{hero_url}", alt: "Property Hero" }
                    div { class: "apply-hero-overlay",
                        div { class: "apply-hero-details",
                            h1 { class: "apply-hero-title", "{prop.address}" }
                            div { class: "apply-hero-subtitle", "{prop.city} • {room.name}" }
                        }
                    }
                }
                div { class: "apply-container", style: "text-align: center; padding: 64px 32px;",
                    span { class: "material-symbols-outlined", style: "font-size: 64px; color: var(--color-success); margin-bottom: 24px;", "check_circle" }
                    h2 { class: "page-title", style: "font-size: 32px; margin-bottom: 12px;", "Application Filed Successfully" }
                    p { style: "color: var(--color-text-secondary); font-size: 15px; margin-bottom: 32px; max-width: 500px; margin-left: auto; margin-right: auto;",
                        "Your vetting profile and verification assets have been successfully queued for review under Reference ID: "
                        strong { style: "font-family: var(--font-mono); font-size: 13px;", "{app_id}" }
                        "."
                    }
                    div { style: "display: flex; gap: 16px; justify-content: center;",
                        a { href: "/admin/portfolio", class: "btn btn-secondary", "Close Tab" }
                    }
                }
            }
        };
    }

    rsx! {
        div {
            // Hero Banner
            div { class: "apply-hero",
                img { src: "{hero_url}", alt: "Property Hero" }
                div { class: "apply-hero-overlay",
                    div { class: "apply-hero-details",
                        h1 { class: "apply-hero-title", "{prop.address}" }
                        div { class: "apply-hero-subtitle", "{prop.city} • {room.name} • ${rent}/pw" }
                    }
                }
            }

            // Form Content Container
            div { class: "apply-container",
                // Steps Indicator
                div { class: "wizard-steps",
                    div { class: "wizard-step active", "data-step": "1",
                        div { class: "wizard-step-number", "1" }
                        span { class: "wizard-step-title", "Personal" }
                    }
                    div { class: "wizard-step", "data-step": "2",
                        div { class: "wizard-step-number", "2" }
                        span { class: "wizard-step-title", "Tenancy" }
                    }
                    div { class: "wizard-step", "data-step": "3",
                        div { class: "wizard-step-number", "3" }
                        span { class: "wizard-step-title", "Background" }
                    }
                    div { class: "wizard-step", "data-step": "4",
                        div { class: "wizard-step-number", "4" }
                        span { class: "wizard-step-title", "Review" }
                    }
                }

                // Application Multi-Step Form
                form { 
                    id: "rental-application-form", 
                    action: "/property/{prop.id}/room/{room.id}/apply", 
                    method: "POST", 
                    enctype: "multipart/form-data",
                    
                    // STEP 1: PERSONAL DETAILS
                    div { class: "step-content", "data-step": "1",
                        h3 { style: "font-size: 24px; margin-bottom: 24px;", "Personal Identity Vitals" }
                        
                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "First Name" }
                                input { type: "text", name: "firstName", class: "form-input", placeholder: "e.g. John", required: true }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Last Name" }
                                input { type: "text", name: "lastName", class: "form-input", placeholder: "e.g. Smith", required: true }
                            }
                        }
                        
                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "Email Address" }
                                input { type: "email", name: "email", class: "form-input", placeholder: "e.g. john@example.com", required: true }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Phone Number" }
                                input { type: "tel", name: "phone", class: "form-input", placeholder: "e.g. 0422111222", required: true }
                            }
                        }

                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "Current Address" }
                                input { type: "text", name: "address", class: "form-input", placeholder: "Street, Suburb, City", required: true }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Date of Birth" }
                                input { type: "date", name: "dob", class: "form-input", required: true }
                            }
                        }

                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "Nationality" }
                                select { name: "nationality", class: "form-select", id: "apply-nationality",
                                    option { value: "aussie", "Australian Citizen / PR" }
                                    option { value: "other", "International" }
                                }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Visa Subclass (if international)" }
                                input { type: "text", name: "visa", class: "form-input", placeholder: "e.g. student 500, WHV 417" }
                            }
                        }
                    }

                    // STEP 2: TENANCY DETAILS
                    div { class: "step-content", "data-step": "2", style: "display: none;",
                        h3 { style: "font-size: 24px; margin-bottom: 24px;", "Tenancy Intent" }

                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "Preferred Move-in Date" }
                                input { type: "date", name: "moveInDate", class: "form-input", required: true }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Length of Stay" }
                                select { name: "lengthOfStay", class: "form-select",
                                    option { value: "12", "12 Months" }
                                    option { value: "6", "6 Months" }
                                    option { value: "3", "3 Months" }
                                    option { value: "other", "Other" }
                                }
                            }
                        }

                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "Do you smoke?" }
                                select { name: "smoking", class: "form-select",
                                    option { value: "no", "No" }
                                    option { value: "yes", "Yes" }
                                }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Do you have pets?" }
                                select { name: "pets", class: "form-select",
                                    option { value: "no", "No" }
                                    option { value: "yes", "Yes" }
                                }
                            }
                        }

                        div { class: "form-group",
                            label { class: "form-label", "Prior Rental Experience?" }
                            select { name: "rentalExperience", class: "form-select", id: "apply-rental-experience",
                                option { value: "no", "No - First time renting" }
                                option { value: "yes", "Yes - I have rental history" }
                            }
                        }

                        // Rental History details (conditional toggling via JS or just input optional)
                        div { id: "rental-history-fields", style: "border-top: 1px solid rgba(44,53,34,0.06); padding-top: 24px; margin-top: 24px;",
                            h4 { style: "font-size: 16px; margin-bottom: 20px; font-family: var(--font-serif);", "Prior Rental Reference" }
                            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                                div { class: "form-group",
                                    label { class: "form-label", "Reference Name" }
                                    input { type: "text", name: "rentalReferenceName", class: "form-input", placeholder: "e.g. Landlord / Property Manager" }
                                }
                                div { class: "form-group",
                                    label { class: "form-label", "Reference Phone" }
                                    input { type: "tel", name: "rentalReferencePhone", class: "form-input", placeholder: "e.g. 0422 111 222" }
                                }
                            }
                            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                                div { class: "form-group",
                                    label { class: "form-label", "Duration of stay" }
                                    input { type: "text", name: "rentalStayDuration", class: "form-input", placeholder: "e.g. 2 Years" }
                                }
                                div { class: "form-group",
                                    label { class: "form-label", "Reason for leaving" }
                                    input { type: "text", name: "rentalReasonToLeave", class: "form-input", placeholder: "e.g. Relocating" }
                                }
                            }
                        }
                    }

                    // STEP 3: BACKGROUND & DOCUMENTS
                    div { class: "step-content", "data-step": "3", style: "display: none;",
                        h3 { style: "font-size: 24px; margin-bottom: 24px;", "Background & Vetting Documents" }

                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "Employment Status" }
                                select { name: "employmentStatus", class: "form-select",
                                    option { value: "full-time", "Full-time Employee" }
                                    option { value: "part-time", "Part-time Employee" }
                                    option { value: "casual", "Casual Employee" }
                                    option { value: "self-employed", "Self-employed" }
                                    option { value: "study", "Student" }
                                }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Occupation / Title" }
                                input { type: "text", name: "occupation", class: "form-input", placeholder: "e.g. Software Engineer, Student" }
                            }
                        }

                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                            div { class: "form-group",
                                label { class: "form-label", "Employer / Uni Name" }
                                input { type: "text", name: "employerName", class: "form-input", placeholder: "e.g. Google, University of Melbourne" }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Employer Phone / Study Field" }
                                input { type: "text", name: "employerPhone", class: "form-input", placeholder: "e.g. Manager phone / Course name" }
                            }
                        }

                        // Income Source Multi-select
                        div { class: "form-group",
                            label { class: "form-label", "Source of Income" }
                            input { type: "hidden", name: "incomeSource", id: "income-source-hidden", value: "salary" }
                            div { class: "multiselect-grid",
                                div { class: "multiselect-card selected", "data-value": "salary", "data-target": "income-source-hidden", "Salary" }
                                div { class: "multiselect-card", "data-value": "savings", "data-target": "income-source-hidden", "Savings" }
                                div { class: "multiselect-card", "data-value": "parental", "data-target": "income-source-hidden", "Parental Support" }
                                div { class: "multiselect-card", "data-value": "scholarship", "data-target": "income-source-hidden", "Scholarship / Govt" }
                            }
                        }

                        // Financial changes
                        div { style: "display: grid; grid-template-columns: 1.2fr 2fr; gap: 20px; border-top: 1px solid rgba(44,53,34,0.06); padding-top: 24px;",
                            div { class: "form-group",
                                label { class: "form-label", "Foresee financial changes?" }
                                select { name: "financialChanges", class: "form-select",
                                    option { value: "no", "No" }
                                    option { value: "yes", "Yes" }
                                }
                            }
                            div { class: "form-group",
                                label { class: "form-label", "Explain expected changes" }
                                input { type: "text", name: "financialChangesDetails", class: "form-input", placeholder: "e.g. Starting new job" }
                            }
                        }

                        // Document Uploads
                        div { style: "border-top: 1px solid rgba(44,53,34,0.06); padding-top: 24px; margin-top: 24px; display: flex; flex-direction: column; gap: 20px;",
                            h4 { style: "font-size: 16px; font-family: var(--font-serif);", "Identity & Income Verification Assets" }
                            
                            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                                div { class: "form-group",
                                    label { class: "form-label", "Identity Proof (Passport/License)" }
                                    label { 
                                        r#for: "file-id-proof",
                                        id: "zone-id-proof", 
                                        class: "upload-zone",
                                        span { class: "material-symbols-outlined upload-icon", "fingerprint" }
                                        p { class: "upload-title", "Select ID File" }
                                        p { class: "upload-subtitle", "PDF, JPEG up to 5MB" }
                                    }
                                    input { 
                                        type: "file", 
                                        name: "id_proof", 
                                        id: "file-id-proof", 
                                        class: "file-input-hidden",
                                        accept: "image/*,application/pdf",
                                        required: true,
                                        "data-zone": "zone-id-proof"
                                    }
                                }
                                
                                div { class: "form-group",
                                    label { class: "form-label", "Income Proof (Bank/Payslip)" }
                                    label { 
                                        r#for: "file-income-proof",
                                        id: "zone-income-proof", 
                                        class: "upload-zone",
                                        span { class: "material-symbols-outlined upload-icon", "receipt_long" }
                                        p { class: "upload-title", "Select Income File" }
                                        p { class: "upload-subtitle", "PDF, JPEG up to 5MB" }
                                    }
                                    input { 
                                        type: "file", 
                                        name: "income_proof", 
                                        id: "file-income-proof", 
                                        class: "file-input-hidden",
                                        accept: "image/*,application/pdf",
                                        required: true,
                                        "data-zone": "zone-income-proof"
                                    }
                                }
                            }
                        }

                        // Emergency Contact
                        div { style: "border-top: 1px solid rgba(44,53,34,0.06); padding-top: 24px; margin-top: 24px;",
                            h4 { style: "font-size: 16px; margin-bottom: 20px; font-family: var(--font-serif);", "Emergency Contact" }
                            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                                div { class: "form-group",
                                    label { class: "form-label", "Contact Name" }
                                    input { type: "text", name: "emergencyContactName", class: "form-input", placeholder: "e.g. Parent, Partner, Friend", required: true }
                                }
                                div { class: "form-group",
                                    label { class: "form-label", "Contact Phone" }
                                    input { type: "tel", name: "emergencyContactPhone", class: "form-input", placeholder: "e.g. 0422 111 222", required: true }
                                }
                            }
                        }

                        div { class: "form-group", style: "margin-top: 24px;",
                            label { class: "form-label", "Additional Vetting Remarks" }
                            textarea { name: "notes", class: "form-textarea", placeholder: "Add details you think would help verify your financial capacity..." }
                        }
                    }

                    // STEP 4: REVIEW & SUBMIT
                    div { class: "step-content", "data-step": "4", style: "display: none;",
                        h3 { style: "font-size: 24px; margin-bottom: 24px;", "Verify Submission Profile" }
                        
                        div { class: "dossier-section", style: "background-color: var(--color-background);",
                            h4 { style: "font-family: var(--font-sans); text-transform: uppercase; font-size: 10px; font-weight: bold; letter-spacing: 0.15em; color: var(--color-text-muted); margin-bottom: 20px;", "Profile Summary" }
                            
                            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px 32px;",
                                div { class: "info-item",
                                    span { class: "info-label", "Applicant Name" }
                                    span { class: "info-value", id: "review-first-name", "..." }
                                    span { class: "info-value", id: "review-last-name", style: "display: none;" }
                                }
                                div { class: "info-item",
                                    span { class: "info-label", "Email Address" }
                                    span { class: "info-value", id: "review-email", "..." }
                                }
                                div { class: "info-item",
                                    span { class: "info-label", "Phone Number" }
                                    span { class: "info-value", id: "review-phone", "..." }
                                }
                                div { class: "info-item",
                                    span { class: "info-label", "Move-in date" }
                                    span { class: "info-value", id: "review-move-in", "..." }
                                }
                                div { class: "info-item",
                                    span { class: "info-label", "Stay Length" }
                                    span { class: "info-value", id: "review-length", "..." }
                                }
                                div { class: "info-item",
                                    span { class: "info-label", "Occupation" }
                                    span { class: "info-value", id: "review-occupation", "..." }
                                }
                            }
                        }

                        div { style: "display: flex; gap: 12px; align-items: flex-start; margin-top: 24px; padding: 0 8px;",
                            input { type: "checkbox", id: "agree-terms", required: true, style: "margin-top: 4px; cursor: pointer;" }
                            label { 
                                r#for: "agree-terms", 
                                style: "font-size: 12px; color: var(--color-text-secondary); cursor: pointer;",
                                "I declare that the information provided is true and accurate. I authorize ZeStay to check my reference assets and run a financial solvency analysis."
                            }
                        }
                    }

                    // WIZARD CONTROLS BUTTONS
                    div { class: "form-actions", style: "margin-top: 40px; border-top: 1px solid rgba(44,53,34,0.06); padding-top: 24px;",
                        button { id: "btn-prev-step", type: "button", class: "btn btn-secondary", style: "display: none;",
                            span { class: "material-symbols-outlined", "chevron_left" }
                            "Previous"
                        }
                        button { id: "btn-next-step", type: "button", class: "btn btn-primary",
                            "Next Step"
                            span { class: "material-symbols-outlined", "chevron_right" }
                        }
                        button { id: "btn-submit-application", type: "submit", class: "btn btn-success", style: "display: none;",
                            span { class: "material-symbols-outlined", "send" }
                            "Submit Vetting Dossier"
                        }
                    }
                }
            }
        }
    }
}
