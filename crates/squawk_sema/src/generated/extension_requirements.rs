// pg version: 19.0
// update via:
//   cargo xtask sync-builtins

use crate::extensions::ExtensionRequirement;

pub(crate) const EXTENSION_REQUIREMENTS: &[ExtensionRequirement] = &[
    ExtensionRequirement {
        name: "bool_plperl",
        requires: &["plperl"],
    },
    ExtensionRequirement {
        name: "bool_plperlu",
        requires: &["plperlu"],
    },
    ExtensionRequirement {
        name: "earthdistance",
        requires: &["cube"],
    },
    ExtensionRequirement {
        name: "h3_postgis",
        requires: &["h3", "postgis", "postgis_raster"],
    },
    ExtensionRequirement {
        name: "hstore_plperl",
        requires: &["hstore", "plperl"],
    },
    ExtensionRequirement {
        name: "hstore_plperlu",
        requires: &["hstore", "plperlu"],
    },
    ExtensionRequirement {
        name: "jsonb_plperl",
        requires: &["plperl"],
    },
    ExtensionRequirement {
        name: "jsonb_plperlu",
        requires: &["plperlu"],
    },
    ExtensionRequirement {
        name: "postgis_raster",
        requires: &["postgis"],
    },
    ExtensionRequirement {
        name: "postgis_sfcgal",
        requires: &["postgis"],
    },
    ExtensionRequirement {
        name: "postgis_topology",
        requires: &["postgis"],
    },
];
