mod supabase;
mod room_status;
mod views;

use axum::{
    extract::{Form, Multipart, Path, Query, State},
    response::{Html, Redirect, IntoResponse},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::net::SocketAddr;
use tower_http::services::ServeDir;
use tracing::{info, error};

use dioxus::prelude::*;
use crate::supabase::{SupabaseClient, PersonalInfo};
use crate::views::{Portfolio, PropertyDetail, Applicants, ApplicantDetail, Apply};

#[derive(Clone)]
struct AppState {
    supabase: SupabaseClient,
}

fn render_admin_page(title: &str, active_tab: &str, element: Element) -> String {
    let body_html = dioxus_ssr::render_element(element);
    let portfolio_class = if active_tab == "portfolio" { "nav-link active" } else { "nav-link" };
    let applicants_class = if active_tab == "applicants" { "nav-link active" } else { "nav-link" };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{} • ZeStay Admin</title>
    <link rel="stylesheet" href="/static/styles.css">
    <script src="/static/app.js" defer></script>
</head>
<body>
    <div class="app-container">
        <div class="sidebar">
            <div class="brand-section">
                <div class="brand-logo">Z</div>
                <div class="brand-name">ZeStay Portal</div>
            </div>
            <div class="nav-links">
                <a href="/admin/portfolio" class="{}">
                    <span class="material-symbols-outlined">domain</span>
                    Portfolio
                </a>
                <a href="/admin/applicants" class="{}">
                    <span class="material-symbols-outlined">badge</span>
                    Applicants
                </a>
            </div>
            <div class="sidebar-footer">
                ZeStay Management v1.0
            </div>
        </div>
        <main class="main-content">
            {}
        </main>
    </div>
</body>
</html>"#,
        title,
        portfolio_class,
        applicants_class,
        body_html
    )
}

fn render_public_page(title: &str, element: Element) -> String {
    let body_html = dioxus_ssr::render_element(element);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{} • ZeStay</title>
    <link rel="stylesheet" href="/static/styles.css">
    <script src="/static/app.js" defer></script>
</head>
<body>
    {}
</body>
</html>"#,
        title,
        body_html
    )
}

#[tokio::main]
async fn main() {
    // Load .env file
    let _ = dotenvy::dotenv();

    // Initialize logging
    tracing_subscriber::fmt::init();

    info!("Starting ZeStay Rental Management Full Stack Server...");

    let supabase = SupabaseClient::new();
    let state = AppState { supabase };

    // Set up Axum router
    let app = Router::new()
        // Admin Portal Pages
        .route("/", get(redirect_to_portfolio))
        .route("/admin/portfolio", get(portfolio_handler))
        .route("/admin/properties/add", post(add_property_handler))
        .route("/admin/properties/:id", get(property_detail_handler))
        .route("/admin/properties/:id/add-room", post(add_room_handler))
        .route("/admin/properties/:id/upload-image", post(upload_property_image_handler))
        .route("/admin/rooms/:id/delete", post(delete_room_handler))
        .route("/admin/applicants", get(applicants_handler))
        .route("/admin/applicants/:id", get(applicant_detail_handler))
        .route("/admin/applicants/:id/action", post(update_status_handler))
        .route("/admin/applicants/:id/save-notes", post(save_notes_handler))
        
        // Public Vetting Apply Form Pages
        .route("/property/:property_id/room/:room_id/apply", get(apply_handler).post(submit_apply_handler))
        
        // Static file serving
        .nest_service("/static", ServeDir::new("src/static"))
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    info!("Server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

// Redirect root to admin portfolio
async fn redirect_to_portfolio() -> Redirect {
    Redirect::to("/admin/portfolio")
}

// Handler: Portfolio Page
async fn portfolio_handler(State(state): State<AppState>) -> impl IntoResponse {
    match state.supabase.get_properties().await {
        Ok(properties) => {
            let html = render_admin_page(
                "Portfolio",
                "portfolio",
                rsx! { Portfolio { properties: properties } }
            );
            Html(html).into_response()
        }
        Err(err) => {
            error!("Error fetching properties: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Internal Database Error: {:?}", err)).into_response()
        }
    }
}

// Form Field Struct for Add Property
#[derive(Deserialize)]
struct AddPropertyInput {
    address: String,
    city: String,
    state: String,
    zip_code: String,
    property_type: String,
}

// Handler: Add Property Action
async fn add_property_handler(
    State(state): State<AppState>,
    Form(input): Form<AddPropertyInput>,
) -> impl IntoResponse {
    match state.supabase.insert_property(
        &input.address,
        &input.city,
        &input.state,
        &input.zip_code,
        &input.property_type,
    ).await {
        Ok(prop) => Redirect::to(&format!("/admin/properties/{}", prop.id)).into_response(),
        Err(err) => {
            error!("Error adding property: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Failed to create property asset.").into_response()
        }
    }
}

// Handler: Property Detail Management Page
async fn property_detail_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let prop_res = state.supabase.get_property_detail(&id).await;
    let rooms_res = state.supabase.get_property_rooms(&id).await;

    match (prop_res, rooms_res) {
        (Ok(Some(property)), Ok(rooms)) => {
            let app_host = "http://localhost:8080".to_string();
            
            let html = render_admin_page(
                "Property Details",
                "portfolio",
                rsx! { 
                    PropertyDetail { 
                        property: property,
                        rooms: rooms,
                        app_host: app_host
                    }
                }
            );
            Html(html).into_response()
        }
        (Ok(None), _) => {
            (axum::http::StatusCode::NOT_FOUND, "Property asset not found.").into_response()
        }
        (Err(err), _) | (_, Err(err)) => {
            error!("Error fetching property detail: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Database fetch failed.").into_response()
        }
    }
}

// Form Field Struct for Add Room
#[derive(Deserialize)]
struct AddRoomInput {
    name: String,
    rent_amount: String,
}

// Handler: Add Room Action
async fn add_room_handler(
    State(state): State<AppState>,
    Path(property_id): Path<String>,
    Form(input): Form<AddRoomInput>,
) -> impl IntoResponse {
    let rent: f64 = input.rent_amount.parse().unwrap_or(0.0);
    match state.supabase.add_room(&property_id, &input.name, rent).await {
        Ok(_) => Redirect::to(&format!("/admin/properties/{}", property_id)).into_response(),
        Err(err) => {
            error!("Error adding room: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Failed to add room inventory.").into_response()
        }
    }
}

// Form Field Struct for Delete Room
#[derive(Deserialize)]
struct DeleteRoomInput {
    property_id: String,
}

// Handler: Delete Room Action
async fn delete_room_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Form(input): Form<DeleteRoomInput>,
) -> impl IntoResponse {
    match state.supabase.delete_room(&id).await {
        Ok(_) => Redirect::to(&format!("/admin/properties/{}", input.property_id)).into_response(),
        Err(err) => {
            error!("Error deleting room: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Failed to delete room.").into_response()
        }
    }
}

// Handler: Upload Property Hero Image Action
async fn upload_property_image_handler(
    State(state): State<AppState>,
    Path(property_id): Path<String>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut file_bytes = Vec::new();
    let mut filename = String::new();
    let mut content_type = String::from("image/jpeg");

    while let Some(field) = multipart.next_field().await.unwrap() {
        if field.name() == Some("image") {
            filename = field.file_name().unwrap_or("image.jpg").to_string();
            content_type = field.content_type().unwrap_or("image/jpeg").to_string();
            file_bytes = field.bytes().await.unwrap().to_vec();
        }
    }

    if file_bytes.is_empty() {
        return (axum::http::StatusCode::BAD_REQUEST, "No file uploaded").into_response();
    }

    // Storage path: properties/{property_id}/{random_uuid}.ext
    let ext = filename.split('.').last().unwrap_or("jpg");
    let random_id = uuid::Uuid::new_v4().to_string();
    let storage_path = format!("properties/{}/{}.{}", property_id, random_id, ext);

    match state.supabase.upload_file(&storage_path, file_bytes, &content_type).await {
        Ok(path) => {
            let _ = state.supabase.insert_document(
                &filename,
                &path,
                "property_image",
                &content_type,
                Some(&property_id),
                None,
                None,
            ).await;
            Redirect::to(&format!("/admin/properties/{}", property_id)).into_response()
        }
        Err(err) => {
            error!("Error uploading property image: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Upload failed.").into_response()
        }
    }
}

// Handler: Applicants List Page
async fn applicants_handler(State(state): State<AppState>) -> impl IntoResponse {
    match state.supabase.get_applicants().await {
        Ok(applications) => {
            let html = render_admin_page(
                "Applicants",
                "applicants",
                rsx! { Applicants { applications: applications } }
            );
            Html(html).into_response()
        }
        Err(err) => {
            error!("Error fetching applications: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Database fetch failed: {:?}", err)).into_response()
        }
    }
}

// Handler: Applicant Dossier Vetting Page
async fn applicant_detail_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.supabase.get_applicant_detail(&id).await {
        Ok(Some(application)) => {
            let html = render_admin_page(
                "Applicant Dossier",
                "applicants",
                rsx! { ApplicantDetail { application: application } }
            );
            Html(html).into_response()
        }
        Ok(None) => {
            (axum::http::StatusCode::NOT_FOUND, "Applicant not found.").into_response()
        }
        Err(err) => {
            error!("Error fetching application detail: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Database fetch failed.").into_response()
        }
    }
}

// Form Field Struct for Status Update
#[derive(Deserialize)]
struct UpdateStatusInput {
    status: String,
}

// Handler: Approve / Reject Action
async fn update_status_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Form(input): Form<UpdateStatusInput>,
) -> impl IntoResponse {
    match state.supabase.update_application_status(&id, &input.status).await {
        Ok(_) => Redirect::to(&format!("/admin/applicants/{}", id)).into_response(),
        Err(err) => {
            error!("Error updating status: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Action processing failed.").into_response()
        }
    }
}

// Form Field Struct for Notes
#[derive(Deserialize)]
struct SaveNotesInput {
    notes: String,
}

// Handler: Save Notes Action
async fn save_notes_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Form(input): Form<SaveNotesInput>,
) -> impl IntoResponse {
    match state.supabase.update_application_notes(&id, &input.notes).await {
        Ok(_) => Redirect::to(&format!("/admin/applicants/{}", id)).into_response(),
        Err(err) => {
            error!("Error updating notes: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Failed to save dossier notes.").into_response()
        }
    }
}

// Query Params for Apply Page (handles successful submits)
#[derive(Deserialize)]
struct ApplyQueryParams {
    success: Option<bool>,
    application_id: Option<String>,
}

// Handler: Render Public Apply Form Page
async fn apply_handler(
    State(state): State<AppState>,
    Path((property_id, room_id)): Path<(String, String)>,
    Query(query): Query<ApplyQueryParams>,
) -> impl IntoResponse {
    let prop_res = state.supabase.get_property_detail(&property_id).await;
    let rooms_res = state.supabase.get_property_rooms(&property_id).await;

    match (prop_res, rooms_res) {
        (Ok(Some(property)), Ok(rooms)) => {
            let room_opt = rooms.into_iter().find(|r| r.id == room_id);
            if let Some(room) = room_opt {
                let html = render_public_page(
                    "Rental Vetting Application",
                    rsx! {
                        Apply { 
                            property: property,
                            room: room,
                            success: query.success.unwrap_or(false),
                            application_id: query.application_id
                        }
                    }
                );
                Html(html).into_response()
            } else {
                (axum::http::StatusCode::NOT_FOUND, "Selected room not found.").into_response()
            }
        }
        (Ok(None), _) => {
            (axum::http::StatusCode::NOT_FOUND, "Property not found.").into_response()
        }
        (Err(err), _) | (_, Err(err)) => {
            error!("Error fetching details for apply form: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Database fetch failed.").into_response()
        }
    }
}

// Handler: Submit Public Application Action (handles multipart form parsing & file uploads)
async fn submit_apply_handler(
    State(state): State<AppState>,
    Path((property_id, room_id)): Path<(String, String)>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut form_fields: HashMap<String, String> = HashMap::new();
    let mut files: HashMap<String, (String, String, Vec<u8>)> = HashMap::new();

    while let Some(field) = multipart.next_field().await.unwrap() {
        let name = field.name().unwrap_or("").to_string();
        if name == "id_proof" || name == "income_proof" {
            let filename = field.file_name().unwrap_or("upload.jpg").to_string();
            let content_type = field.content_type().unwrap_or("application/pdf").to_string();
            let bytes = field.bytes().await.unwrap().to_vec();
            if !bytes.is_empty() {
                files.insert(name, (filename, content_type, bytes));
            }
        } else {
            let value = field.text().await.unwrap();
            form_fields.insert(name, value);
        }
    }

    let notes = form_fields.remove("notes").unwrap_or_default();
    let income_source_raw = form_fields.get("incomeSource").cloned().unwrap_or_else(|| "salary".to_string());
    let income_source: Vec<String> = income_source_raw.split(',').map(|s| s.trim().to_string()).collect();

    let personal_info = PersonalInfo {
        first_name: form_fields.get("firstName").cloned(),
        last_name: form_fields.get("lastName").cloned(),
        email: form_fields.get("email").cloned(),
        phone: form_fields.get("phone").cloned(),
        address: form_fields.get("address").cloned(),
        dob: form_fields.get("dob").cloned(),
        nationality: form_fields.get("nationality").cloned(),
        visa: form_fields.get("visa").cloned(),
        
        move_in_date: form_fields.get("moveInDate").cloned(),
        length_of_stay: form_fields.get("lengthOfStay").cloned(),
        smoking: form_fields.get("smoking").cloned(),
        pets: form_fields.get("pets").cloned(),
        rental_experience: form_fields.get("rentalExperience").cloned(),
        rental_reference_name: form_fields.get("rentalReferenceName").cloned(),
        rental_reference_phone: form_fields.get("rentalReferencePhone").cloned(),
        rental_stay_duration: form_fields.get("rentalStayDuration").cloned(),
        rental_reason_to_leave: form_fields.get("rentalReasonToLeave").cloned(),
        
        employment_status: form_fields.get("employmentStatus").cloned(),
        occupation: form_fields.get("occupation").cloned(),
        employer_name: form_fields.get("employerName").cloned(),
        employer_phone: form_fields.get("employerPhone").cloned(),
        employer_email: form_fields.get("employerEmail").cloned(),
        university_name: form_fields.get("universityName").cloned(),
        field_of_study: form_fields.get("fieldOfStudy").cloned(),
        income_source: Some(income_source),
        financial_changes: form_fields.get("financialChanges").cloned(),
        financial_changes_details: form_fields.get("financialChangesDetails").cloned(),
        
        emergency_contact_name: form_fields.get("emergencyContactName").cloned(),
        emergency_contact_phone: form_fields.get("emergencyContactPhone").cloned(),
        
        notes: Some(notes.clone()),
        ..Default::default()
    };

    match state.supabase.submit_application(&property_id, &room_id, personal_info, &notes).await {
        Ok(app) => {
            for (type_name, (filename, content_type, bytes)) in files {
                let ext = filename.split('.').last().unwrap_or("pdf");
                let storage_path = format!("{}/{}.{}", app.id, type_name, ext);
                
                if let Ok(path) = state.supabase.upload_file(&storage_path, bytes, &content_type).await {
                    let _ = state.supabase.insert_document(
                        &filename,
                        &path,
                        &type_name,
                        &content_type,
                        Some(&property_id),
                        Some(&room_id),
                        Some(&app.id),
                    ).await;
                }
            }
            
            Redirect::to(&format!(
                "/property/{}/room/{}/apply?success=true&application_id={}",
                property_id, room_id, app.id
            )).into_response()
        }
        Err(err) => {
            error!("Error submitting application: {:?}", err);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Failed to submit rental application.").into_response()
        }
    }
}
