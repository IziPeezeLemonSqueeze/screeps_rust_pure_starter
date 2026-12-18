//! `ConstructionSite` actions: <https://docs.screeps.com/api/#ConstructionSite>.

use crate::engine_not_touch::intent::{Intent, ObjRef};

/// `constructionSite.remove()`: remove the construction site.
/// <https://docs.screeps.com/api/#ConstructionSite.remove>
pub fn remove(construction_site: ObjRef) -> Intent {
    Intent::new(construction_site, "remove", vec![])
}
