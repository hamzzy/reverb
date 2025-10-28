from typing import List, Dict
import logging

logger = logging.getLogger(__name__)

class QualityScorer:
    def __init__(self, inference_engine):
        self.engine = inference_engine
        
    async def score_results(
        self,
        query: str,
        results: List[Dict],
        expected_score: float = 0.8,
    ) -> Dict:
        """
        Evaluate result quality and determine if retry is needed
        
        Returns:
            {
                "quality_score": 0.85,
                "should_retry": False,
                "issues": [],
                "suggestions": []
            }
        """
        if not results:
            return {
                "quality_score": 0.0,
                "should_retry": True,
                "issues": ["No results returned"],
                "suggestions": ["Broaden query", "Remove strict filters"],
            }
        
        # Build evaluation prompt
        prompt = self._build_evaluation_prompt(query, results[:5])
        
        # Get LLM evaluation
        completion = await self.engine.generate(
            prompts=[prompt],
            max_tokens=256,
            temperature=0.3,  # Lower temp for consistent evaluation
        )
        
        # Parse evaluation
        evaluation = self._parse_evaluation(completion[0])
        
        # Combine with heuristic scores
        final_score = self._combine_scores(evaluation, results)
        
        return {
            "quality_score": final_score,
            "should_retry": final_score < expected_score,
            "issues": evaluation.get("issues", []),
            "suggestions": evaluation.get("suggestions", []),
        }
    
    def _build_evaluation_prompt(self, query: str, results: List[Dict]) -> str:
        results_text = "\n".join([
            f"{i+1}. {r.get('_source', {}).get('title', 'N/A')}"
            for i, r in enumerate(results)
        ])
        
        return f"""Evaluate search result quality on a scale of 0-100.

Query: {query}

Top Results:
{results_text}

Criteria:
- Relevance to query intent
- Result diversity
- Completeness

Respond in JSON format:
{{
    "score": 85,
    "issues": ["..."],
    "suggestions": ["..."]
}}"""
    
    def _parse_evaluation(self, completion: str) -> Dict:
        """Parse LLM evaluation output"""
        # Simple parsing - in production, use proper JSON parsing
        try:
            import json
            return json.loads(completion)
        except:
            # Fallback parsing
            return {
                "score": 75,
                "issues": ["Could not parse evaluation"],
                "suggestions": ["Improve query specificity"]
            }
    
    def _combine_scores(self, llm_eval: Dict, results: List) -> float:
        """Combine LLM and heuristic scores"""
        llm_score = llm_eval.get("score", 50) / 100.0
        
        # Heuristic factors
        count_score = min(len(results) / 10.0, 1.0)  # Prefer 10+ results
        score_variance = self._calculate_score_variance(results)
        
        # Weighted combination
        final_score = (
            llm_score * 0.6 +
            count_score * 0.2 +
            (1 - score_variance) * 0.2
        )
        
        return final_score
    
    def _calculate_score_variance(self, results: List) -> float:
        """Calculate variance in result scores"""
        if len(results) < 2:
            return 0.0
        
        scores = [r.get("_score", 0) for r in results]
        if not scores:
            return 0.0
        
        mean_score = sum(scores) / len(scores)
        variance = sum((score - mean_score) ** 2 for score in scores) / len(scores)
        
        # Normalize variance (0-1 scale)
        return min(variance / (mean_score ** 2), 1.0) if mean_score > 0 else 0.0
