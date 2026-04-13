/// Messaging module - handles notifications and message queue
pub mod queue;
pub mod consumer;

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
