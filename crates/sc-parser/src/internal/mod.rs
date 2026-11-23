//! 内部实现：解码、预检、DOM、候选评分、剥离、签名、块、元数据、置信度、文本与统计（骨架期占位）。

pub(crate) mod blocks;
pub(crate) mod candidate;
pub(crate) mod confidence;
pub(crate) mod decode;
pub(crate) mod documents;
pub(crate) mod dom;
pub(crate) mod format;
pub(crate) mod metadata;
pub(crate) mod precheck;
pub(crate) mod signature;
pub(crate) mod stats;
pub(crate) mod strip;
pub(crate) mod text;
