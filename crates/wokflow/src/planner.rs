//! Compile-time DAG planning types and `const` graph algorithms.

use crate::module::{ModuleInfo, Producer};

/// Precomputed topological execution order for a compiled workflow or target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan<const N: usize> {
    order: [usize; N],
    len: usize,
    modules: &'static [ModuleInfo],
}

impl<const N: usize> Plan<N> {
    #[doc(hidden)]
    pub const fn new(order: [usize; N], len: usize, modules: &'static [ModuleInfo]) -> Self {
        Self {
            order,
            len,
            modules,
        }
    }

    /// Returns declaration-local module slot indices in precomputed dependency order.
    pub fn indices(&self) -> &[usize] {
        &self.order[..self.len]
    }

    /// Returns an exact-size iterator over module metadata in precomputed dependency order.
    pub fn modules(&self) -> impl ExactSizeIterator<Item = &ModuleInfo> {
        self.indices().iter().map(|&idx| &self.modules[idx])
    }
}

/// Result of compile-time topological sorting.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompileResult<const N: usize> {
    pub order: [usize; N],
    pub cycle_node: Option<usize>,
}

/// Static workflow metadata shared by planning and execution.
#[doc(hidden)]
pub trait CompiledWorkflow {
    const NAME: &'static str;
    const MODULES: &'static [ModuleInfo];
}

/// Static compile-time dependency adjacency and whole-workflow topological order.
#[doc(hidden)]
pub trait OrderAccess<const N: usize>: CompiledWorkflow {
    const DEPS: [&'static [usize]; N];
    const COMPILE_RESULT: CompileResult<N> = compile_order(&Self::DEPS);
    const WHOLE_ORDER: [usize; N] = Self::COMPILE_RESULT.order;
}

/// Compile-time pruned prerequisite plan for a requested output type `T`.
#[doc(hidden)]
pub trait TargetPlan<T, const N: usize> {
    const TARGET_PLAN: Plan<N>;
    const TARGET_PLAN_REF: &'static Plan<N> = &Self::TARGET_PLAN;
}

impl<W, T, const N: usize> TargetPlan<T, N> for W
where
    W: OrderAccess<N> + Producer<T>,
{
    const TARGET_PLAN: Plan<N> = {
        let (order, len) =
            compile_target(&W::DEPS, &W::WHOLE_ORDER, <W as Producer<T>>::MODULE_INDEX);
        Plan::new(order, len, W::MODULES)
    };
}

/// Computes a producer-before-consumer topological order or reports a cycle participant.
#[doc(hidden)]
pub const fn compile_order<const N: usize>(deps: &[&[usize]; N]) -> CompileResult<N> {
    const UNVISITED: u8 = 0;
    const VISITING: u8 = 1;
    const VISITED: u8 = 2;

    let mut state = [UNVISITED; N];
    let mut order = [0usize; N];
    let mut out_len = 0usize;

    let mut stack_node = [0usize; N];
    let mut stack_next = [0usize; N];

    let mut start = 0usize;
    while start < N {
        if state[start] != UNVISITED {
            start += 1;
            continue;
        }

        state[start] = VISITING;
        stack_node[0] = start;
        stack_next[0] = 0;
        let mut depth = 1usize;

        while depth > 0 {
            let top = depth - 1;
            let node = stack_node[top];
            let edge_idx = stack_next[top];
            let node_deps = deps[node];

            if edge_idx < node_deps.len() {
                stack_next[top] = edge_idx + 1;
                let dep = node_deps[edge_idx];
                match state[dep] {
                    UNVISITED => {
                        state[dep] = VISITING;
                        stack_node[depth] = dep;
                        stack_next[depth] = 0;
                        depth += 1;
                    }
                    VISITING => {
                        return CompileResult {
                            order,
                            cycle_node: Some(dep),
                        };
                    }
                    _ => {}
                }
            } else {
                state[node] = VISITED;
                order[out_len] = node;
                out_len += 1;
                depth -= 1;
            }
        }

        start += 1;
    }

    CompileResult {
        order,
        cycle_node: None,
    }
}

/// Returns `true` when the workflow is nonempty and weakly connected.
#[doc(hidden)]
pub const fn is_connected<const N: usize>(deps: &[&[usize]; N]) -> bool {
    if N == 0 {
        return false;
    }
    if N == 1 {
        return true;
    }

    let mut parent = [0usize; N];
    let mut rank = [0usize; N];
    let mut index = 0usize;
    while index < N {
        parent[index] = index;
        index += 1;
    }

    let mut components = N;
    let mut node = 0usize;
    while node < N {
        let node_deps = deps[node];
        let mut edge = 0usize;
        while edge < node_deps.len() {
            let dep = node_deps[edge];
            let root_a = find_root(&mut parent, node);
            let root_b = find_root(&mut parent, dep);
            if root_a != root_b {
                if rank[root_a] < rank[root_b] {
                    parent[root_a] = root_b;
                } else if rank[root_a] > rank[root_b] {
                    parent[root_b] = root_a;
                } else {
                    parent[root_b] = root_a;
                    rank[root_a] += 1;
                }
                components -= 1;
            }
            edge += 1;
        }
        node += 1;
    }

    components == 1
}

/// Computes the pruned topological order containing only `target` and its transitive prerequisites.
#[doc(hidden)]
pub const fn compile_target<const N: usize>(
    deps: &[&[usize]; N],
    whole_order: &[usize; N],
    target: usize,
) -> ([usize; N], usize) {
    let mut needed = [false; N];
    needed[target] = true;

    let mut reverse_idx = N;
    while reverse_idx > 0 {
        reverse_idx -= 1;
        let node = whole_order[reverse_idx];
        if needed[node] {
            let node_deps = deps[node];
            let mut edge = 0usize;
            while edge < node_deps.len() {
                needed[node_deps[edge]] = true;
                edge += 1;
            }
        }
    }

    let mut order = [0usize; N];
    let mut len = 0usize;
    let mut forward_idx = 0usize;
    while forward_idx < N {
        let node = whole_order[forward_idx];
        if needed[node] {
            order[len] = node;
            len += 1;
        }
        forward_idx += 1;
    }

    (order, len)
}

const fn find_root<const N: usize>(parent: &mut [usize; N], mut node: usize) -> usize {
    while parent[node] != node {
        let next = parent[node];
        parent[node] = parent[next];
        node = next;
    }
    node
}

#[cfg(test)]
mod tests {
    use super::{Plan, compile_order, compile_target, is_connected};
    use crate::module::ModuleInfo;

    const SAMPLE_MODULES: [ModuleInfo; 4] = [
        ModuleInfo::new("receipt", &["Subtotal", "Shipping"], "Receipt"),
        ModuleInfo::new("shipping", &["Prices"], "Shipping"),
        ModuleInfo::new("load_prices", &[], "Prices"),
        ModuleInfo::new("subtotal", &["Prices"], "Subtotal"),
    ];

    fn position_of(order: &[usize], node: usize) -> usize {
        order
            .iter()
            .position(|&item| item == node)
            .expect("node must appear in order")
    }

    #[test]
    fn compile_order_places_producers_before_consumers_and_deduplicates_edges() {
        // 0: receipt <- [3, 1]
        // 1: shipping <- [2, 2] (duplicate edge)
        // 2: load_prices <- []
        // 3: subtotal <- [2]
        let deps: [&[usize]; 4] = [&[3, 1], &[2, 2], &[], &[2]];
        let result = compile_order(&deps);

        assert_eq!(result.cycle_node, None);
        assert_eq!(result.order.len(), 4);
        assert!(position_of(&result.order, 2) < position_of(&result.order, 1));
        assert!(position_of(&result.order, 2) < position_of(&result.order, 3));
        assert!(position_of(&result.order, 1) < position_of(&result.order, 0));
        assert!(position_of(&result.order, 3) < position_of(&result.order, 0));

        let mut sorted = result.order;
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3]);
    }

    #[test]
    fn compile_order_detects_self_cycle() {
        // 0 depends on 1, 1 depends on 1 (self-cycle)
        let deps: [&[usize]; 2] = [&[1], &[1]];
        let result = compile_order(&deps);

        assert_eq!(result.cycle_node, Some(1));
    }

    #[test]
    fn compile_order_detects_multi_module_cycle_and_excludes_downstream_node() {
        // 0 (downstream blocked) -> 1 -> 2 -> 3 -> 1 (cycle is {1, 2, 3})
        let deps: [&[usize]; 4] = [&[1], &[2], &[3], &[1]];
        let result = compile_order(&deps);

        let cycle = result.cycle_node.expect("expected a cycle participant");
        assert!(
            matches!(cycle, 1..=3),
            "expected cycle participant in {{1, 2, 3}}, got {cycle}"
        );
    }

    #[test]
    fn is_connected_handles_empty_singleton_connected_and_disconnected_graphs() {
        let empty: [&[usize]; 0] = [];
        assert!(!is_connected(&empty));

        let singleton: [&[usize]; 1] = [&[]];
        assert!(is_connected(&singleton));

        // Diamond with shared producer
        let diamond: [&[usize]; 4] = [&[3, 1], &[2], &[], &[2]];
        assert!(is_connected(&diamond));

        // Multiple sources converging on one consumer
        let converging: [&[usize]; 4] = [&[], &[], &[], &[0, 1, 2]];
        assert!(is_connected(&converging));

        // Two branches sharing a source
        let branching: [&[usize]; 3] = [&[], &[0], &[0]];
        assert!(is_connected(&branching));

        // Isolated module alongside a chain
        let isolated: [&[usize]; 3] = [&[], &[2], &[]];
        assert!(!is_connected(&isolated));

        // Two disjoint chains
        let disjoint_chains: [&[usize]; 4] = [&[], &[0], &[], &[2]];
        assert!(!is_connected(&disjoint_chains));
    }

    #[test]
    fn compile_target_prunes_unrelated_branches() {
        // 0: source, 1: left(0), 2: right(0), 3: target(1), 4: unrelated(2)
        let deps: [&[usize]; 5] = [&[], &[0], &[0], &[1], &[2]];
        let whole = compile_order(&deps);
        assert_eq!(whole.cycle_node, None);

        let (order, len) = compile_target(&deps, &whole.order, 3);
        let slice = &order[..len];
        assert_eq!(slice, &[0, 1, 3]);

        // Source-only target
        let (src_order, src_len) = compile_target(&deps, &whole.order, 0);
        assert_eq!(&src_order[..src_len], &[0]);
    }

    #[test]
    fn plan_exposes_indices_and_exact_size_module_iterator() {
        let plan = Plan::new([2, 3, 1, 0], 2, &SAMPLE_MODULES);
        assert_eq!(plan.indices(), &[2, 3]);

        let mut iter = plan.modules();
        assert_eq!(iter.len(), 2);
        assert_eq!(iter.next().map(ModuleInfo::name), Some("load_prices"));
        assert_eq!(iter.len(), 1);
        assert_eq!(iter.next().map(ModuleInfo::name), Some("subtotal"));
        assert_eq!(iter.len(), 0);
        assert_eq!(iter.next(), None);
    }
}
