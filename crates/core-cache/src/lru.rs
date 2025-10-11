use moka::sync::Cache;
pub fn cache<K:Eq+std::hash::Hash+std::marker::Send+std::marker::Sync+'static,V:Clone+std::marker::Send+std::marker::Sync+'static>() -> Cache<K,V> { Cache::new(10_000) }
