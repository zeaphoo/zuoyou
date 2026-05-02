/// Messaging module - handles notifications and message queue
pub mod queue;
pub mod consumer;
pub mod external_consumer;

// Re-export commonly used types
pub use queue::{
    Message,
    MessageQueue,
    MessageProcessor,
    MessageHandler,
    MessageType,
    MessagePriority,
    MessageQueueStats,
    ConsoleMessageHandler,
};

pub use consumer::{
    MessageConsumer,
    ConsumerManager,
    ConsumerConfig,
    ConsumerStats,
    MessageSource,
    ExternalMessage,
    MessageHandler as ExternalMessageHandler,
    TradingSignalHandler,
    MarketDataHandler,
};

pub use external_consumer::{
    ExternalMessageConsumer,
    ExternalMessage as ExtMessage,
    ProducerState,
    ProducerConnection,
    ProducerStatus,
    ExternalMessageHandler as ExtMessageHandler,
};
