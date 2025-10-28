REWRITE_PROMPTS = {
    "semantic_expansion": """You are an Elasticsearch query optimization expert. Your task is to rewrite the user's query to improve search relevance.

Original Query: {query}
Index: {index_name}
Schema: {field_schema}

Generate 3 optimized Elasticsearch query variants that:
1. Expand synonyms and related terms
2. Boost important fields appropriately
3. Use fuzzy matching where appropriate
4. Add filters for common use cases

For each variant, provide:
- The complete Elasticsearch query JSON
- Brief reasoning for the changes

Format:
1. {{elasticsearch query json}}
Reasoning: ...

2. {{elasticsearch query json}}
Reasoning: ...
""",

    "broadening": """The previous query returned no results. Generate broader query variants.

Original Query: {query}
Previous Attempts: {previous_attempts}

Generate 3 broader queries that:
1. Remove overly specific filters
2. Use broader synonyms
3. Apply fuzzy matching with higher fuzziness
4. Consider OR instead of AND for multi-term queries
""",

    "narrowing": """The previous query returned too many low-quality results. Generate more specific queries.

Original Query: {query}
Previous Attempts: {previous_attempts}

Generate 3 narrower queries that:
1. Add more specific filters
2. Require exact phrase matches where appropriate
3. Boost relevance-critical fields higher
4. Use AND instead of OR for multi-term queries
""",
}
