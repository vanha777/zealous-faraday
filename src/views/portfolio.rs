use dioxus::prelude::*;
use crate::supabase::Property;
use crate::room_status::is_room_occupied;

#[derive(Props, Clone, PartialEq)]
pub struct PortfolioProps {
    pub properties: Vec<Property>,
}

pub fn Portfolio(props: PortfolioProps) -> Element {
    let properties = &props.properties;
    
    // Calculate total statistics
    let active_listings = properties.len();
    
    let mut total_rooms = 0;
    let mut occupied_rooms = 0;
    
    for prop in properties {
        if let Some(rooms) = &prop.rooms {
            total_rooms += rooms.len();
            for room in rooms {
                if is_room_occupied(room) {
                    occupied_rooms += 1;
                }
            }
        }
    }
    
    let occupancy_rate = if total_rooms > 0 {
        (occupied_rooms as f64 / total_rooms as f64 * 100.0).round() as i64
    } else {
        0
    };

    rsx! {
        div {
            // Header Action Row
            div { class: "header-row",
                div { class: "header-title-area",
                    h2 { class: "page-title", "Portfolio" }
                    div { class: "stats-grid",
                        div { class: "stat-card",
                            span { class: "stat-label", "Active Listings" }
                            span { class: "stat-value", "{active_listings}" }
                        }
                        div { class: "stat-card",
                            span { class: "stat-label", "Occupancy" }
                            span { class: "stat-value accent", "{occupancy_rate}%" }
                        }
                        div { class: "stat-card",
                            span { class: "stat-label", "Rooms Occupied" }
                            span { class: "stat-value", "{occupied_rooms}/{total_rooms}" }
                        }
                    }
                }
                div { class: "top-action-bar",
                    button { 
                        class: "btn btn-primary",
                        "data-open-dialog": "add-property-dialog",
                        span { class: "material-symbols-outlined", "add" }
                        "Add Property"
                    }
                }
            }

            // Listings List
            if properties.is_empty() {
                div { class: "empty-state",
                    span { class: "material-symbols-outlined empty-icon", "domain_disabled" }
                    h3 { class: "empty-title", "No properties yet" }
                    p { class: "empty-description", "Start building your portfolio by adding your first property asset." }
                    button { 
                        class: "btn btn-primary",
                        "data-open-dialog": "add-property-dialog",
                        "Get Started"
                    }
                }
            } else {
                div { class: "listings-table",
                    div { class: "listings-header",
                        div { "Image" }
                        div { "Property" }
                        div { "Occupancy" }
                        div { "Yield" }
                        div { style: "text-align: right", "Action" }
                    }
                    div { class: "listings-body",
                        for prop in properties.iter() {
                            {
                                // Find hero image (document_type == 'property_image')
                                let hero_image = prop.documents.as_ref()
                                    .and_then(|docs| docs.iter().find(|d| d.document_type.as_deref() == Some("property_image")))
                                    .map(|d| format!("https://pibsphzzfemucgaxpcan.supabase.co/storage/v1/object/public/documents/{}", d.storage_path));
                                
                                let prop_occupied = prop.rooms.as_ref()
                                    .map(|rooms| rooms.iter().filter(|r| is_room_occupied(r)).count())
                                    .unwrap_or(0);
                                let prop_rooms_count = prop.rooms.as_ref().map(|r| r.len()).unwrap_or(0);
                                
                                let prop_yield: f64 = prop.rooms.as_ref()
                                    .map(|rooms| rooms.iter().map(|r| r.rent_amount.unwrap_or(0.0)).sum())
                                    .unwrap_or(0.0);

                                rsx! {
                                    div { class: "listing-row", key: "{prop.id}",
                                        div { class: "listing-image-placeholder",
                                            if let Some(url) = hero_image {
                                                img { src: "{url}", alt: "{prop.address}" }
                                            } else {
                                                span { class: "material-symbols-outlined", "home" }
                                            }
                                        }
                                        div {
                                            h3 { class: "listing-address", "{prop.address}" }
                                            div { class: "listing-meta", "{prop.city} • {prop.property_type.as_deref().unwrap_or(\"House\")}" }
                                        }
                                        div {
                                            span { class: "listing-badge", "{prop_occupied}/{prop_rooms_count} Occupied" }
                                        }
                                        div { class: "listing-yield", "${prop_yield}/pw" }
                                        div { class: "listing-action",
                                            a { href: "/admin/properties/{prop.id}", class: "action-link",
                                                "Manage"
                                                span { class: "material-symbols-outlined", "arrow_forward" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Add Property Dialog
            div { id: "add-property-dialog", class: "dialog-overlay",
                div { class: "dialog",
                    div { style: "display: flex; justify-content: space-between; align-items: center; margin-bottom: 24px;",
                        h3 { class: "dialog-title", style: "margin: 0;", "Add Property" }
                        button { class: "close-btn close-dialog",
                            span { class: "material-symbols-outlined", "close" }
                        }
                    }
                    form { action: "/admin/properties/add", method: "POST",
                        div { class: "form-group",
                            label { class: "form-label", "Street Address" }
                            input { type: "text", name: "address", class: "form-input", placeholder: "e.g. 58 Ryan Street", required: true }
                        }
                        div { class: "form-group",
                            label { class: "form-label", "City" }
                            input { type: "text", name: "city", class: "form-input", placeholder: "e.g. Footscray", required: true }
                        }
                        div { class: "form-group",
                            label { class: "form-label", "State" }
                            input { type: "text", name: "state", class: "form-input", placeholder: "e.g. VIC", required: true }
                        }
                        div { class: "form-group",
                            label { class: "form-label", "Zip Code" }
                            input { type: "text", name: "zip_code", class: "form-input", placeholder: "e.g. 3011", required: true }
                        }
                        div { class: "form-group",
                            label { class: "form-label", "Property Type" }
                            select { name: "property_type", class: "form-select",
                                option { value: "House", "House" }
                                option { value: "Apartment", "Apartment" }
                                option { value: "Studio", "Studio" }
                            }
                        }
                        div { class: "form-actions",
                            button { type: "button", class: "btn btn-secondary close-dialog", "Cancel" }
                            button { type: "submit", class: "btn btn-primary", "Create Property" }
                        }
                    }
                }
            }
        }
    }
}
