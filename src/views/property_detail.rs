use dioxus::prelude::*;
use crate::supabase::{Property, Room};
use crate::room_status::{get_effective_room_status, get_room_occupancy_info};

#[derive(Props, Clone, PartialEq)]
pub struct PropertyDetailProps {
    pub property: Property,
    pub rooms: Vec<Room>,
    pub app_host: String, // e.g. "http://localhost:8080"
}

pub fn PropertyDetail(props: PropertyDetailProps) -> Element {
    let prop = &props.property;
    let rooms = &props.rooms;
    let host = &props.app_host;

    // Find property image
    let hero_image = prop.documents.as_ref()
        .and_then(|docs| docs.iter().find(|d| d.document_type.as_deref() == Some("property_image")))
        .map(|d| format!("https://pibsphzzfemucgaxpcan.supabase.co/storage/v1/object/public/documents/{}", d.storage_path));

    rsx! {
        div {
            // Navigation Back Link
            nav { style: "margin-bottom: 24px;",
                a { href: "/admin/portfolio", class: "action-link", style: "display: inline-flex; align-items: center; gap: 8px; font-size: 10px; font-weight: bold; text-transform: uppercase; letter-spacing: 0.15em;",
                    span { class: "material-symbols-outlined", "arrow_back" }
                    "Back to Portfolio"
                }
            }

            // Header Section
            div { class: "header-row", style: "align-items: center;",
                div { class: "header-title-area",
                    h2 { class: "page-title", "{prop.address}" }
                    div { class: "page-subtitle", "{prop.city}, {prop.state} {prop.zip_code} • {prop.property_type.as_deref().unwrap_or(\"House\")}" }
                }
                div { class: "top-action-bar",
                    button { 
                        class: "btn btn-secondary",
                        "data-open-dialog": "upload-image-dialog",
                        span { class: "material-symbols-outlined", "image" }
                        "Upload Image"
                    }
                    button { 
                        class: "btn btn-primary",
                        "data-open-dialog": "add-room-dialog",
                        span { class: "material-symbols-outlined", "add" }
                        "Add Room"
                    }
                }
            }

            // Hero and details grid
            div { class: "dossier-grid", style: "margin-bottom: 48px;",
                div { class: "dossier-section", style: "padding: 0; overflow: hidden; height: 350px; background-color: var(--color-surface-container); display: flex; align-items: center; justify-content: center;",
                    if let Some(url) = hero_image {
                        img { src: "{url}", style: "width: 100%; height: 100%; object-fit: cover;" }
                    } else {
                        div { style: "text-align: center; color: var(--color-text-muted);",
                            span { class: "material-symbols-outlined", style: "font-size: 64px;", "home" }
                            p { style: "margin-top: 8px; font-weight: bold; font-size: 12px; text-transform: uppercase; letter-spacing: 0.1em;", "No Property Image Uploaded" }
                        }
                    }
                }

                // Property info card
                div { class: "dossier-section",
                    span { class: "section-tag", "Property Asset Vitals" }
                    div { style: "display: flex; flex-direction: column; gap: 24px;",
                        div { class: "info-item",
                            span { class: "info-label", "Total Rooms" }
                            span { class: "info-value", "{rooms.len()}" }
                        }
                        div { class: "info-item",
                            span { class: "info-label", "Address Profile" }
                            span { class: "info-value", "{prop.address}, {prop.city}" }
                        }
                        div { class: "info-item",
                            span { class: "info-label", "State / Zip" }
                            span { class: "info-value", "{prop.state} {prop.zip_code}" }
                        }
                    }
                }
            }

            // Rooms Section
            div { style: "margin-bottom: 48px;",
                h3 { style: "font-size: 24px; margin-bottom: 24px;", "Room Inventory" }
                if rooms.is_empty() {
                    div { class: "empty-state", style: "padding: 48px 24px;",
                        span { class: "material-symbols-outlined empty-icon", "king_bed" }
                        h3 { class: "empty-title", "No rooms created" }
                        p { class: "empty-description", "Get started by adding individual rooms to this property asset." }
                        button { class: "btn btn-primary", "data-open-dialog": "add-room-dialog", "Add Room" }
                    }
                } else {
                    div { style: "display: flex; flex-direction: column; gap: 24px;",
                        for room in rooms.iter() {
                            {
                                let status = get_effective_room_status(room);
                                let occ_info = get_room_occupancy_info(room);
                                let rent = room.rent_amount.unwrap_or(0.0);
                                let apply_link = format!("{}/property/{}/room/{}/apply", host, prop.id, room.id);
                                let copy_target_id = format!("link-{}", room.id);
                                
                                let status_badge_class = match status {
                                    "occupied" => "badge-status status-approved",
                                    "unavailable" => "badge-status status-rejected",
                                    _ => "badge-status status-pending",
                                };

                                rsx! {
                                    div { class: "dossier-section", key: "{room.id}", style: "margin-bottom: 0;",
                                        div { style: "display: flex; justify-content: space-between; align-items: flex-start; flex-wrap: wrap; gap: 24px;",
                                            div { style: "flex: 1; min-width: 250px;",
                                                div { style: "display: flex; align-items: center; gap: 12px; margin-bottom: 8px;",
                                                    h4 { style: "font-size: 20px; font-family: var(--font-serif); font-weight: bold; margin: 0;", "{room.name}" }
                                                    span { class: status_badge_class, "{status}" }
                                                }
                                                div { style: "font-size: 16px; font-weight: bold; color: var(--color-accent); font-family: var(--font-mono); margin-bottom: 16px;", "${rent}/pw" }
                                                
                                                if let Some(occ) = occ_info {
                                                    div { style: "background-color: var(--color-background); border: 1px solid rgba(44, 53, 34, 0.05); border-radius: var(--border-radius-md); padding: 16px; margin-top: 16px;",
                                                        span { class: "info-label", style: "margin-bottom: 8px; display: block;", "Active Tenant" }
                                                        div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 16px;",
                                                            div { class: "info-item",
                                                                span { class: "info-label", "Name" }
                                                                a { href: "/admin/applicants/{occ.application_id}", class: "info-value", style: "text-decoration: underline; color: var(--color-accent);", "{occ.tenant_name}" }
                                                            }
                                                            div { class: "info-item",
                                                                span { class: "info-label", "Lease End Date" }
                                                                span { class: "info-value", "{occ.end_date} ({occ.expires_in_months}m)" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            
                                            // Action controls
                                            div { style: "display: flex; flex-direction: column; gap: 12px; align-items: flex-end;",
                                                form { action: "/admin/rooms/{room.id}/delete", method: "POST",
                                                    input { type: "hidden", name: "property_id", value: "{prop.id}" }
                                                    button { type: "submit", class: "btn btn-danger", style: "padding: 8px 16px;",
                                                        span { class: "material-symbols-outlined", "delete" }
                                                        "Remove"
                                                    }
                                                }
                                                
                                                // Link Copy Box
                                                div { style: "width: 320px;",
                                                    span { class: "info-label", "Public Vetting Link" }
                                                    div { class: "copy-box",
                                                        input { 
                                                            type: "text", 
                                                            id: "{copy_target_id}", 
                                                            class: "copy-input", 
                                                            value: "{apply_link}", 
                                                            readonly: true 
                                                        }
                                                        button { 
                                                            type: "button", 
                                                            class: "btn-copy", 
                                                            "data-target": "{copy_target_id}",
                                                            span { class: "material-symbols-outlined", "content_copy" }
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

            // Documents / Image Inventory
            div { class: "dossier-section",
                span { class: "section-tag", "Documents & Images Inventory" }
                {
                    let docs = prop.documents.as_ref();
                    if docs.is_none() || docs.unwrap().is_empty() {
                        rsx! {
                            p { style: "color: var(--color-text-muted); font-style: italic;", "No documents uploaded for this asset." }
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
                                                    span { class: "material-symbols-outlined", "description" }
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

            // Dialogs
            // 1. Add Room Dialog
            div { id: "add-room-dialog", class: "dialog-overlay",
                div { class: "dialog",
                    div { style: "display: flex; justify-content: space-between; align-items: center; margin-bottom: 24px;",
                        h3 { class: "dialog-title", style: "margin: 0;", "Add Room" }
                        button { class: "close-btn close-dialog",
                            span { class: "material-symbols-outlined", "close" }
                        }
                    }
                    form { action: "/admin/properties/{prop.id}/add-room", method: "POST",
                        div { class: "form-group",
                            label { class: "form-label", "Room Name/ID" }
                            input { type: "text", name: "name", class: "form-input", placeholder: "e.g. Room 1 (Front Double)", required: true }
                        }
                        div { class: "form-group",
                            label { class: "form-label", "Weekly Rent Amount ($)" }
                            input { type: "number", name: "rent_amount", step: "0.01", class: "form-input", placeholder: "e.g. 330.00", required: true }
                        }
                        div { class: "form-actions",
                            button { type: "button", class: "btn btn-secondary close-dialog", "Cancel" }
                            button { type: "submit", class: "btn btn-primary", "Create Room" }
                        }
                    }
                }
            }

            // 2. Upload Image Dialog
            div { id: "upload-image-dialog", class: "dialog-overlay",
                div { class: "dialog",
                    div { style: "display: flex; justify-content: space-between; align-items: center; margin-bottom: 24px;",
                        h3 { class: "dialog-title", style: "margin: 0;", "Upload Asset Image" }
                        button { class: "close-btn close-dialog",
                            span { class: "material-symbols-outlined", "close" }
                        }
                    }
                    form { 
                        action: "/admin/properties/{prop.id}/upload-image", 
                        method: "POST", 
                        enctype: "multipart/form-data",
                        
                        div { class: "form-group",
                            label { class: "form-label", "Select Property Image" }
                            label { 
                                r#for: "property-image-file",
                                id: "upload-zone-property",
                                class: "upload-zone",
                                span { class: "material-symbols-outlined upload-icon", "image" }
                                p { class: "upload-title", "Click to select property image" }
                                p { class: "upload-subtitle", "JPEG, PNG up to 5MB" }
                            }
                            input { 
                                type: "file", 
                                id: "property-image-file", 
                                name: "image", 
                                class: "file-input-hidden",
                                accept: "image/*",
                                required: true,
                                "data-zone": "upload-zone-property"
                            }
                        }
                        div { class: "form-actions",
                            button { type: "button", class: "btn btn-secondary close-dialog", "Cancel" }
                            button { type: "submit", class: "btn btn-primary", "Upload Asset Image" }
                        }
                    }
                }
            }
        }
    }
}
