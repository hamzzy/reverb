from typing import List, Dict, Optional
from .strategies import RewriteStrategy
from .prompts import REWRITE_PROMPTS
import logging

logger = logging.getLogger(__name__)

class QueryRewriter:
    def __init__(self, inference_engine):
        self.engine = inference_engine
        
    async def rewrite(
        self,
        original_query: str,
        context: Dict,
        iteration: int = 1,
        previous_results: Optional[List] = None,
    ) -> List[Dict]:
        """
        Generate rewritten query variants
        
        Returns:
            List of rewritten queries with metadata
        """
        # Select strategy based on iteration and context
        strategy = self._select_strategy(iteration, context, previous_results)
        
        # Build prompt
        prompt = self._build_prompt(
            original_query,
            context,
            strategy,
            previous_results,
        )
        
        # Generate rewrites
        completions = await self.engine.generate(
            prompts=[prompt],
            max_tokens=512,
            temperature=0.7 if iteration == 1 else 0.9,  # More creative on retries
        )
        
        # Parse and structure rewrites
        rewrites = self._parse_rewrites(completions[0])
        
        return rewrites
    
    def _select_strategy(
        self,
        iteration: int,
        context: Dict,
        previous_results: Optional[List],
    ) -> RewriteStrategy:
        """Select rewrite strategy based on iteration and results"""
        if iteration == 1:
            return RewriteStrategy.SEMANTIC_EXPANSION
        elif iteration == 2:
            if previous_results and len(previous_results) == 0:
                # No results, try broader query
                return RewriteStrategy.BROADENING
            else:
                # Too many results, try narrowing
                return RewriteStrategy.NARROWING
        else:
            # Last attempt: use multiple strategies
            return RewriteStrategy.HYBRID
    
    def _build_prompt(
        self,
        query: str,
        context: Dict,
        strategy: RewriteStrategy,
        previous_results: Optional[List],
    ) -> str:
        """Build prompt for query rewriting"""
        template = REWRITE_PROMPTS[strategy]
        
        return template.format(
            query=query,
            index_name=context.get("index", "unknown"),
            field_schema=context.get("schema", ""),
            previous_attempts=self._format_previous_attempts(previous_results),
            strategy=strategy.value,
        )
    
    def _parse_rewrites(self, completion: str) -> List[Dict]:
        """Parse LLM output into structured rewrites"""
        # Expected format:
        # 1. [ES Query JSON]
        # Reasoning: ...
        # 2. [ES Query JSON]
        # Reasoning: ...
        
        rewrites = []
        # Parse logic here...
        # For now, return a mock rewrite
        rewrites.append({
            "es_query": {"query": {"match": {"_all": completion[:100]}}},
            "reasoning": "Generated rewrite",
            "strategy": "semantic_expansion"
        })
        
        return rewrites
    
    def _format_previous_attempts(self, previous_results: Optional[List]) -> str:
        """Format previous attempts for prompt"""
        if not previous_results:
            return "None"
        
        return f"Previous results count: {len(previous_results)}"
