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

/// The products the rule was settled on, as they are in the built-in
/// catalogue. A refresh that adds a missing weight can move one: check it
/// against the table in docs/PLAN.md, then update this list.
#[test]
fn the_built_in_catalogue_gives_the_states_agreed() {
    let (catalogue, _) = fit_core::embedded::load().unwrap();
    let state = |key: &str| {
        let (_, _, p) = catalogue.product(key).unwrap_or_else(|| panic!("no {key}"));
        p.stretch_state()
    };
    for key in ["iron-heart/555-sst", "iron-heart/555-sst-blk"] {
        assert_eq!(state(key), StretchState::Rigid, "{key}");
    }
    for key in [
        "naked-and-famous/high-skinny-black-power-stretch",
        "naked-and-famous/skinny-black-power-stretch",
        "naked-and-famous/maudie-slub-nep-stretch",
        "naked-and-famous/strong-guy-stretch-selvedge",
    ] {
        assert_eq!(state(key), StretchState::Stretch, "{key}");
    }
    let not_sure: Vec<String> = catalogue
        .brands
        .iter()
        .flat_map(|b| b.products().map(move |(_, p)| (b, p)))
        .filter(|(_, p)| p.stretch_state() == StretchState::NotSure)
        .map(|(b, p)| format!("{}/{}", b.id, p.id))
        .collect();
    assert_eq!(not_sure, ["nudie/lean-dean-dry-japan-selvage"]);
}
