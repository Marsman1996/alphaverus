use vstd::prelude::*;

verus! {

// Declare ghost predicates P and Q
spec fn P(x: int) -> bool;

spec fn Q(x: int) -> bool;

// Method translated to a Verus function
fn test()
    requires
        forall|x: int| P(x) && Q(x),
    ensures
        Q(0),
{
    assert(P(0)); // This triggers the universal quantifier via the "trigger"
}

fn main() {}
}