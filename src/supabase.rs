use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Property {
    pub id: String,
    pub address: String,
    pub unit_number: Option<String>,
    pub city: String,
    pub state: String,
    pub zip_code: String,
    pub property_type: Option<String>,
    pub status: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    
    // Joined relations
    pub rooms: Option<Vec<Room>>,
    pub documents: Option<Vec<Document>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub property_id: String,
    pub rent_amount: Option<f64>,
    pub security_deposit: Option<f64>,
    pub status: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    
    // Joined relations
    pub documents: Option<Vec<Document>>,
    pub applications: Option<Vec<Application>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub id: String,
    pub name: String,
    pub property_id: Option<String>,
    pub room_id: Option<String>,
    pub lease_id: Option<String>,
    pub application_id: Option<String>,
    pub profile_id: Option<String>,
    pub storage_path: String,
    pub document_type: Option<String>,
    pub mime_type: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tenant {
    pub id: String,
    pub date_of_birth: Option<String>,
    pub occupation: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonalInfo {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub dob: Option<String>,
    pub gender: Option<String>,
    pub nationality: Option<String>,
    pub visa: Option<String>,
    pub occupation: Option<String>,
    pub employment_status: Option<String>,
    pub income_source: Option<Vec<String>>,
    pub financial_changes: Option<String>,
    pub financial_changes_details: Option<String>,
    pub employer_name: Option<String>,
    pub employer_phone: Option<String>,
    pub employer_email: Option<String>,
    pub university_name: Option<String>,
    pub field_of_study: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_phone: Option<String>,
    pub move_in_date: Option<String>,
    pub length_of_stay: Option<String>,
    pub smoking: Option<String>,
    pub pets: Option<String>,
    pub rental_experience: Option<String>,
    pub rental_reference_name: Option<String>,
    pub rental_reference_phone: Option<String>,
    pub rental_reason_to_leave: Option<String>,
    pub rental_stay_duration: Option<String>,
    pub notes: Option<String>,
    pub income: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Application {
    pub id: String,
    pub property_id: Option<String>,
    pub room_id: Option<String>,
    pub tenant_id: Option<String>,
    pub status: Option<String>, // 'pending', 'approved', 'rejected'
    pub notes: Option<String>,
    pub personal_info: Option<PersonalInfo>,
    pub applied_at: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    
    // Joined relations
    pub profiles: Option<Profile>,
    pub properties: Option<Property>,
    pub rooms: Option<Room>,
    pub documents: Option<Vec<Document>>,
}

#[derive(Clone)]
pub struct SupabaseClient {
    url: String,
    anon_key: String,
    client: reqwest::Client,
}

impl SupabaseClient {
    pub fn new() -> Self {
        let url = std::env::var("SUPABASE_URL")
            .unwrap_or_else(|_| "https://pibsphzzfemucgaxpcan.supabase.co".to_string());
        let anon_key = std::env::var("SUPABASE_ANON_KEY")
            .unwrap_or_else(|_| "sb_publishable_LSpG-uGFfLVj-n8rEf27HA_lRnmbDDE".to_string());
        
        let client = reqwest::Client::new();
        Self { url, anon_key, client }
    }

    fn headers(&self) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("apikey", reqwest::header::HeaderValue::from_str(&self.anon_key).unwrap());
        headers.insert(
            "Authorization",
            reqwest::header::HeaderValue::from_str(&format!("Bearer {}", self.anon_key)).unwrap(),
        );
        headers
    }

    pub fn get_public_url(&self, path: &str) -> String {
        format!("{}/storage/v1/object/public/documents/{}", self.url, path)
    }

    // PROPERTIES REST
    pub async fn get_properties(&self) -> Result<Vec<Property>, reqwest::Error> {
        let url = format!("{}/rest/v1/properties?select=*,rooms(*,applications(id,status,personal_info)),documents(*)", self.url);
        let res = self.client.get(&url)
            .headers(self.headers())
            .send()
            .await?;
        
        let mut properties: Vec<Property> = res.json().await?;
        
        // Sort documents so that the latest is first (property hero image)
        for prop in &mut properties {
            if let Some(docs) = &mut prop.documents {
                docs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            }
        }
        
        Ok(properties)
    }

    pub async fn get_property_detail(&self, id: &str) -> Result<Option<Property>, reqwest::Error> {
        let url = format!("{}/rest/v1/properties?id=eq.{}&select=*,documents(*)", self.url, id);
        let res = self.client.get(&url)
            .headers(self.headers())
            .send()
            .await?;
        
        let status = res.status();
        if !status.is_success() {
            return res.error_for_status().map(|_| None);
        }

        let mut list: Vec<Property> = res.json().await?;
        if list.is_empty() {
            return Ok(None);
        }
        
        let mut prop = list.remove(0);
        if let Some(docs) = &mut prop.documents {
            docs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        }
        
        Ok(Some(prop))
    }

    pub async fn get_property_rooms(&self, property_id: &str) -> Result<Vec<Room>, reqwest::Error> {
        let url = format!(
            "{}/rest/v1/rooms?property_id=eq.{}&select=*,documents(*),applications(*)",
            self.url, property_id
        );
        let res = self.client.get(&url)
            .headers(self.headers())
            .send()
            .await?;
        
        let mut rooms: Vec<Room> = res.json().await?;
        for room in &mut rooms {
            if let Some(docs) = &mut room.documents {
                docs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            }
        }
        
        Ok(rooms)
    }

    pub async fn update_property(&self, id: &str, address: &str, city: &str, state: &str, zip_code: &str, property_type: &str) -> Result<(), reqwest::Error> {
        let url = format!("{}/rest/v1/properties?id=eq.{}", self.url, id);
        let body = serde_json::json!({
            "address": address,
            "city": city,
            "state": state,
            "zip_code": zip_code,
            "property_type": property_type,
            "updated_at": chrono::Utc::now().to_rfc3339()
        });

        self.client.patch(&url)
            .headers(self.headers())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        
        Ok(())
    }

    pub async fn insert_property(&self, address: &str, city: &str, state: &str, zip_code: &str, property_type: &str) -> Result<Property, reqwest::Error> {
        let url = format!("{}/rest/v1/properties", self.url);
        let body = serde_json::json!({
            "address": address,
            "city": city,
            "state": state,
            "zip_code": zip_code,
            "property_type": property_type,
            "status": "available",
            "created_at": chrono::Utc::now().to_rfc3339(),
            "updated_at": chrono::Utc::now().to_rfc3339()
        });

        let res = self.client.post(&url)
            .headers(self.headers())
            .header("Prefer", "return=representation")
            .json(&body)
            .send()
            .await?;
        
        let mut inserted: Vec<Property> = res.json().await?;
        Ok(inserted.remove(0))
    }

    // ROOMS REST
    pub async fn add_room(&self, property_id: &str, name: &str, rent_amount: f64) -> Result<Room, reqwest::Error> {
        let url = format!("{}/rest/v1/rooms", self.url);
        let body = serde_json::json!({
            "property_id": property_id,
            "name": name,
            "rent_amount": rent_amount,
            "status": "available",
            "created_at": chrono::Utc::now().to_rfc3339(),
            "updated_at": chrono::Utc::now().to_rfc3339()
        });

        let res = self.client.post(&url)
            .headers(self.headers())
            .header("Prefer", "return=representation")
            .json(&body)
            .send()
            .await?;
        
        let mut inserted: Vec<Room> = res.json().await?;
        Ok(inserted.remove(0))
    }

    pub async fn delete_room(&self, room_id: &str) -> Result<(), reqwest::Error> {
        let url = format!("{}/rest/v1/rooms?id=eq.{}", self.url, room_id);
        self.client.delete(&url)
            .headers(self.headers())
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    // APPLICATIONS REST
    pub async fn get_applicants(&self) -> Result<Vec<Application>, reqwest::Error> {
        let url = format!(
            "{}/rest/v1/applications?select=*,profiles:tenant_id(*),properties:property_id(*),rooms:room_id(*)&order=applied_at.desc",
            self.url
        );
        let res = self.client.get(&url)
            .headers(self.headers())
            .send()
            .await?;
        
        res.json().await
    }

    pub async fn get_applicant_detail(&self, id: &str) -> Result<Option<Application>, reqwest::Error> {
        let url = format!(
            "{}/rest/v1/applications?id=eq.{}&select=*,profiles:tenant_id(*),properties:property_id(*),rooms:room_id(*),documents(*)",
            self.url, id
        );
        let res = self.client.get(&url)
            .headers(self.headers())
            .send()
            .await?;
        
        let status = res.status();
        if !status.is_success() {
            return res.error_for_status().map(|_| None);
        }

        let mut list: Vec<Application> = res.json().await?;
        if list.is_empty() {
            return Ok(None);
        }
        
        Ok(Some(list.remove(0)))
    }

    pub async fn update_application_status(&self, id: &str, status: &str) -> Result<(), reqwest::Error> {
        // First check if there is an approved status
        let url = format!("{}/rest/v1/applications?id=eq.{}", self.url, id);
        
        if status == "approved" {
            // Get the application info first
            let app_res = self.client.get(&url)
                .headers(self.headers())
                .send()
                .await?;
            let apps: Vec<Application> = app_res.json().await?;
            if !apps.is_empty() {
                let app = &apps[0];
                if let Some(ref info) = app.personal_info {
                    let email = info.email.clone().unwrap_or_default();
                    
                    // 1. Resolve Profile from email
                    let profile_url = format!("{}/rest/v1/profiles?email=eq.{}", self.url, email);
                    let profile_res = self.client.get(&profile_url)
                        .headers(self.headers())
                        .send()
                        .await?;
                    let profiles: Vec<Profile> = profile_res.json().await?;
                    
                    if !profiles.is_empty() {
                        let profile_id = &profiles[0].id;
                        
                        // 2. Upsert Tenant record
                        let tenant_url = format!("{}/rest/v1/tenants", self.url);
                        let dob = info.dob.clone();
                        let occ = info.occupation.clone();
                        let emg_name = info.emergency_contact_name.clone();
                        let emg_phone = info.emergency_contact_phone.clone();
                        
                        let tenant_body = serde_json::json!({
                            "id": profile_id,
                            "date_of_birth": dob,
                            "occupation": occ,
                            "emergency_contact_name": emg_name,
                            "emergency_contact_phone": emg_phone,
                            "updated_at": chrono::Utc::now().to_rfc3339()
                        });
                        
                        let _ = self.client.post(&tenant_url)
                            .headers(self.headers())
                            .header("Prefer", "resolution=merge-duplicates")
                            .json(&tenant_body)
                            .send()
                            .await;
                        
                        // 3. Update application status and link tenant_id
                        let body = serde_json::json!({
                            "status": status,
                            "tenant_id": profile_id,
                            "updated_at": chrono::Utc::now().to_rfc3339()
                        });
                        
                        self.client.patch(&url)
                            .headers(self.headers())
                            .json(&body)
                            .send()
                            .await?
                            .error_for_status()?;
                        return Ok(());
                    }
                }
            }
        }
        
        // Simple update for reject or if no profile exists yet
        let body = serde_json::json!({
            "status": status,
            "updated_at": chrono::Utc::now().to_rfc3339()
        });
        
        self.client.patch(&url)
            .headers(self.headers())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        
        Ok(())
    }

    pub async fn update_application_notes(&self, id: &str, notes: &str) -> Result<(), reqwest::Error> {
        let url = format!("{}/rest/v1/applications?id=eq.{}", self.url, id);
        let body = serde_json::json!({
            "notes": notes,
            "updated_at": chrono::Utc::now().to_rfc3339()
        });

        self.client.patch(&url)
            .headers(self.headers())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        
        Ok(())
    }

    pub async fn submit_application(
        &self,
        property_id: &str,
        room_id: &str,
        personal_info: PersonalInfo,
        notes: &str,
    ) -> Result<Application, reqwest::Error> {
        let url = format!("{}/rest/v1/applications", self.url);
        
        // Build JSON representation
        let body = serde_json::json!({
            "property_id": property_id,
            "room_id": if room_id.is_empty() { serde_json::Value::Null } else { serde_json::Value::String(room_id.to_string()) },
            "status": "pending",
            "personal_info": personal_info,
            "notes": notes,
            "applied_at": chrono::Utc::now().to_rfc3339(),
            "created_at": chrono::Utc::now().to_rfc3339(),
            "updated_at": chrono::Utc::now().to_rfc3339()
        });

        let res = self.client.post(&url)
            .headers(self.headers())
            .header("Prefer", "return=representation")
            .json(&body)
            .send()
            .await?;
        
        let mut list: Vec<Application> = res.json().await?;
        Ok(list.remove(0))
    }

    // STORAGE UPLOAD
    pub async fn upload_file(&self, path: &str, bytes: Vec<u8>, mime_type: &str) -> Result<String, reqwest::Error> {
        let url = format!("{}/storage/v1/object/documents/{}", self.url, path);
        
        let mut headers = self.headers();
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            reqwest::header::HeaderValue::from_str(mime_type).unwrap(),
        );

        let res = self.client.post(&url)
            .headers(headers)
            .body(bytes)
            .send()
            .await?;
        
        res.error_for_status()?;
        
        Ok(path.to_string())
    }

    // INSERT DOCUMENT
    pub async fn insert_document(
        &self,
        name: &str,
        storage_path: &str,
        document_type: &str,
        mime_type: &str,
        property_id: Option<&str>,
        room_id: Option<&str>,
        application_id: Option<&str>,
    ) -> Result<(), reqwest::Error> {
        let url = format!("{}/rest/v1/documents", self.url);
        let body = serde_json::json!({
            "name": name,
            "storage_path": storage_path,
            "document_type": document_type,
            "mime_type": mime_type,
            "property_id": property_id,
            "room_id": room_id,
            "application_id": application_id,
            "created_at": chrono::Utc::now().to_rfc3339(),
            "updated_at": chrono::Utc::now().to_rfc3339()
        });

        self.client.post(&url)
            .headers(self.headers())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        
        Ok(())
    }
}
