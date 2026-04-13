/// WebSocket handler for real-time data push
use axum::{
    extract::{
        ws::{WebSocket, WebSocketUpgrade, Message},
        State,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::{
    broadcast,
    RwLock,
};
use tracing::{info, warn, error, debug};

/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    /// Trade notification
    Trade(TradeNotification),
    /// Order update
    Order(OrderUpdate),
    /// Price update
    Price(PriceUpdate),
    /// Balance update
    Balance(BalanceUpdate),
    /// Status update
    Status(StatusUpdate),
    /// Error message
    Error(ErrorMessage),
    /// Custom message
    Custom(String, serde_json::Value),
}

/// Trade notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeNotification {
    pub trade_id: i64,
    pub pair: String,
    pub side: String, // 'entry' or 'exit'
    pub open_rate: f64,
    pub amount: f64,
    pub profit: Option<f64>,
    pub profit_pct: Option<f64>,
    pub timestamp: String,
}

/// Order update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderUpdate {
    pub order_id: String,
    pub pair: String,
    pub side: String,
    pub status: String,
    pub price: f64,
    pub amount: f64,
    pub timestamp: String,
}

/// Price update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceUpdate {
    pub pair: String,
    pub bid: f64,
    pub ask: f64,
    pub last: f64,
    pub volume: f64,
    pub timestamp: String,
}

/// Balance update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceUpdate {
    pub currency: String,
    pub free: f64,
    pub used: f64,
    pub total: f64,
}

/// Status update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusUpdate {
    pub state: String,
    pub message: String,
    pub timestamp: String,
}

/// Error message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorMessage {
    pub code: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
}

/// WebSocket broadcast channel
pub struct WsHub {
    /// Broadcast sender
    sender: broadcast::Sender<WsMessage>,
    /// Connected clients count
    clients: Arc<RwLock<usize>>,
}

impl WsHub {
    /// Create new WebSocket hub
    pub fn new(buffer_size: usize) -> Self {
        let (sender, _) = broadcast::channel(buffer_size);
        Self {
            sender,
            clients: Arc::new(RwLock::new(0)),
        }
    }

    /// Get sender clone
    pub fn sender(&self) -> broadcast::Sender<WsMessage> {
        self.sender.clone()
    }

    /// Increment client count
    pub async fn add_client(&self) {
        let mut clients = self.clients.write().await;
        *clients += 1;
        info!("WebSocket client connected. Total: {}", *clients);
    }

    /// Decrement client count
    pub async fn remove_client(&self) {
        let mut clients = self.clients.write().await;
        if *clients > 0 {
            *clients -= 1;
        }
        info!("WebSocket client disconnected. Total: {}", *clients);
    }

    /// Get connected clients count
    pub async fn client_count(&self) -> usize {
        *self.clients.read().await
    }

    /// Broadcast message to all clients
    pub fn broadcast(&self, message: WsMessage) {
        if let Err(e) = self.sender.send(message) {
            warn!("Failed to broadcast message: {}", e);
        }
    }

    /// Send trade notification
    pub fn notify_trade(&self, notification: TradeNotification) {
        self.broadcast(WsMessage::Trade(notification));
    }

    /// Send order update
    pub fn notify_order(&self, update: OrderUpdate) {
        self.broadcast(WsMessage::Order(update));
    }

    /// Send price update
    pub fn notify_price(&self, update: PriceUpdate) {
        self.broadcast(WsMessage::Price(update));
    }

    /// Send balance update
    pub fn notify_balance(&self, update: BalanceUpdate) {
        self.broadcast(WsMessage::Balance(update));
    }

    /// Send status update
    pub fn notify_status(&self, update: StatusUpdate) {
        self.broadcast(WsMessage::Status(update));
    }

    /// Send error message
    pub fn notify_error(&self, error: ErrorMessage) {
        self.broadcast(WsMessage::Error(error));
    }
}

/// WebSocket upgrade handler
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<crate::api_server::server::ApiState>>,
) -> impl IntoResponse {
    let ws_hub = state.ws_hub.clone();
    ws.on_upgrade(move |socket| handle_socket(socket, ws_hub))
}

/// Handle individual WebSocket connection
async fn handle_socket(socket: WebSocket, ws_hub: Arc<WsHub>) {
    ws_hub.add_client().await;

    let (mut sender, mut receiver) = socket.split();
    let mut rx = ws_hub.sender().subscribe();

    // Task to receive messages from client
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let json = serde_json::to_string(&msg).unwrap_or_else(|e| {
                error!("Failed to serialize message: {}", e);
                "{}".to_string()
            });

            if let Err(e) = sender.send(Message::Text(json.into())).await {
                error!("Failed to send message: {}", e);
                break;
            }
        }
    });

    // Task to handle incoming messages from client
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    debug!("Received message: {}", text);
                    // Parse and handle client message
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                        debug!("Parsed JSON: {:?}", value);
                        // TODO: Handle client commands (subscribe, unsubscribe, etc.)
                    }
                }
                Message::Close(close) => {
                    info!("Client sent close frame: {:?}", close);
                    break;
                }
                Message::Ping(_data) => {
                    // Auto-pong is handled by axum
                    debug!("Received ping");
                }
                Message::Pong(_) => {
                    debug!("Received pong");
                }
                _ => {}
            }
        }
    });

    // Wait for either task to finish
    tokio::select! {
        _ = send_task => {
            debug!("Send task finished");
        }
        _ = recv_task => {
            debug!("Receive task finished");
        }
    }

    ws_hub.remove_client().await;
}

/// Helper to create trade notification
pub fn create_trade_notification(
    trade_id: i64,
    pair: &str,
    side: &str,
    open_rate: f64,
    amount: f64,
    profit: Option<f64>,
    profit_pct: Option<f64>,
) -> TradeNotification {
    TradeNotification {
        trade_id,
        pair: pair.to_string(),
        side: side.to_string(),
        open_rate,
        amount,
        profit,
        profit_pct,
        timestamp: chrono::Utc::now().to_rfc3339(),
    }
}

/// Helper to create order update
pub fn create_order_update(
    order_id: &str,
    pair: &str,
    side: &str,
    status: &str,
    price: f64,
    amount: f64,
) -> OrderUpdate {
    OrderUpdate {
        order_id: order_id.to_string(),
        pair: pair.to_string(),
        side: side.to_string(),
        status: status.to_string(),
        price,
        amount,
        timestamp: chrono::Utc::now().to_rfc3339(),
    }
}

/// Helper to create price update
pub fn create_price_update(
    pair: &str,
    bid: f64,
    ask: f64,
    last: f64,
    volume: f64,
) -> PriceUpdate {
    PriceUpdate {
        pair: pair.to_string(),
        bid,
        ask,
        last,
        volume,
        timestamp: chrono::Utc::now().to_rfc3339(),
    }
}
