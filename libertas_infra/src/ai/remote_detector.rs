use async_trait::async_trait;
use libertas_core::{
    ai::{BoundingBox, FaceDetector},
    error::{CoreError, CoreResult},
};

pub struct RemoteNatsFaceDetector {
    client: async_nats::Client,
    subject: String,
}

impl RemoteNatsFaceDetector {
    pub fn new(client: async_nats::Client, subject: &str) -> Self {
        Self {
            client,
            subject: subject.to_string(),
        }
    }
}

#[async_trait]
impl FaceDetector for RemoteNatsFaceDetector {
    //TODO: I don't think this is the most efficient way to send image bytes over NATS, we probably would want to use some protobuf or some other thing
    async fn detect_faces(&self, image_bytes: &[u8]) -> CoreResult<Vec<BoundingBox>> {
        println!("Offloading face detection to remote worker via NATS...");

        let bytes = image_bytes.to_vec();

        let response = self
            .client
            .request(self.subject.clone(), bytes.into())
            .await
            .map_err(|e| CoreError::Unknown(format!("NATS request failed: {}", e)))?;

        let boxes: Vec<BoundingBox> = serde_json::from_slice(&response.payload)
            .map_err(|e| CoreError::Unknown(format!("Failed to parse remote response: {}", e)))?;

        Ok(boxes)
    }
}
