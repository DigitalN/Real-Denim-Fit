//! Which products count as stretch, which as rigid, and which we can't tell.
mod common;

use common::*;
use fit_core::catalogue::{Fibre, StretchState};

fn state(name: &str, elastane: Option<f64>, weight_oz: Option<f64>) -> StretchState {
    let mut p = product("p", "C", vec![]);
    p.name = name.into();
    p.fabric.composition = elastane.and_then(stretch);
    p.fabric.weight_oz = weight_oz;
    p.stretch_state()
}

#[test]
fn denim_without_elastane_is_rigid_whatever_its_weight_or_name() {
    for name in ["Selvedge", "Stretch Selvedge"] {
        for weight in [None, Some(11.0), Some(16.0), Some(21.0)] {
            assert_eq!(
                state(name, Some(0.0), weight),
                StretchState::Rigid,
                "{name}, {weight:?}"
            );
        }
    }
}

#[test]
fn a_composition_that_isnt_stated_is_rigid_whatever_the_weight_or_name() {
    for name in ["Selvedge", "Stretch Selvedge"] {
        for weight in [None, Some(11.0), Some(16.0), Some(21.0)] {
            assert_eq!(state(name, None, weight), StretchState::Rigid, "{name}, {weight:?}");
        }
    }
}

#[test]
fn elastane_under_16_oz_is_stretch_whatever_the_name() {
    for name in ["Selvedge", "Stretch Selvedge"] {
        for weight in [9.0, 14.0, 15.9] {
            assert_eq!(
                state(name, Some(2.0), Some(weight)),
                StretchState::Stretch,
                "{name}, {weight}"
            );
        }
    }
}

#[test]
fn elastane_at_16_oz_or_more_is_rigid_even_if_the_name_says_stretch() {
    for name in ["Selvedge", "Stretch Selvedge"] {
        for weight in [16.0, 21.0] {
            assert_eq!(
                state(name, Some(2.0), Some(weight)),
                StretchState::Rigid,
                "{name}, {weight}"
            );
        }
    }
}

#[test]
fn elastane_with_no_weight_is_stretch_when_the_name_says_so_in_any_case() {
    for name in ["Black Power Stretch", "STRETCH selvedge", "Slub, stretch-selvedge"] {
        assert_eq!(state(name, Some(2.0), None), StretchState::Stretch, "{name}");
    }
}

#[test]
fn elastane_with_no_weight_and_no_word_in_the_name_is_not_sure() {
    for name in ["Dry Japan Selvage", "", "Stretched Out Selvedge"] {
        assert_eq!(state(name, Some(2.0), None), StretchState::NotSure, "{name}");
    }
}

#[test]
fn every_name_brands_use_for_elastane_counts() {
    for fibre in ["elastane", "Polyurethane", "spandex", " Lycra ", "PU"] {
        let mut p = product("p", "C", vec![]);
        p.fabric.weight_oz = Some(12.0);
        p.fabric.composition = Some(vec![Fibre {
            fibre: fibre.into(),
            percent: 1.0,
        }]);
        assert_eq!(p.stretch_state(), StretchState::Stretch, "{fibre}");
    }
}

/// The products the rule was settled on, copied from the catalogue as it was
/// on 24 December 2026, so a catalogue refresh can't break this.
#[test]
fn the_products_the_rule_was_settled_on_get_the_states_agreed() {
    use StretchState::*;
    for (name, elastane, weight_oz, agreed) in [
        // Iron Heart 555-sst and 555-sst-blk
        ("21oz Shinayaka Selvedge Denim - Indigo", 2.0, Some(21.0), Rigid),
        ("21oz Shinayaka Selvedge Denim - Black", 2.0, Some(21.0), Rigid),
        // Naked & Famous High Skinny and Skinny, Maudie, Strong Guy
        ("Black Power Stretch", 5.0, None, Stretch),
        ("Slub Nep Stretch", 2.0, None, Stretch),
        ("Stretch Selvedge", 2.0, None, Stretch),
        // Nudie Lean Dean
        ("Dry Japan Selvage", 2.0, None, NotSure),
    ] {
        assert_eq!(state(name, Some(elastane), weight_oz), agreed, "{name}");
    }
}

/// Holds whatever a catalogue refresh brings: it names no product.
#[test]
fn every_product_in_the_built_in_catalogue_gets_a_state_its_fabric_allows() {
    let (catalogue, _) = fit_core::embedded::load().unwrap();
    for (_, p) in catalogue.brands.iter().flat_map(|b| b.products()) {
        let elastane = p.fabric.elastane_percent() > 0.0;
        let allowed: &[StretchState] = match p.fabric.weight_oz {
            _ if !elastane => &[StretchState::Rigid],
            Some(oz) if oz < 16.0 => &[StretchState::Stretch],
            Some(_) => &[StretchState::Rigid],
            None => &[StretchState::Stretch, StretchState::NotSure],
        };
        assert!(
            allowed.contains(&p.stretch_state()),
            "{}: {:?}",
            p.id,
            p.stretch_state()
        );
    }
}

/// `ui/app.js` looks its words up by these.
#[test]
fn the_states_are_written_the_way_the_screens_read_them() {
    let written = |s: StretchState| serde_json::to_value(s).unwrap();
    assert_eq!(written(StretchState::Rigid), "rigid");
    assert_eq!(written(StretchState::Stretch), "stretch");
    assert_eq!(written(StretchState::NotSure), "not-sure");
}
