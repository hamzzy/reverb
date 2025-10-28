from enum import Enum

class RewriteStrategy(Enum):
    SEMANTIC_EXPANSION = "semantic_expansion"
    BROADENING = "broadening"
    NARROWING = "narrowing"
    HYBRID = "hybrid"
