use crate::{
    core::{
        CallOptions, YfClient, YfError,
        conversions::decimal_from_f64,
        quotesummary,
        wire::{RawNum, WireValue},
    },
    esg::wire::V10Result,
};
use paft::fundamentals::esg::{EsgInvolvement, EsgScores, EsgSummary};

pub(super) async fn fetch_esg_scores(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<EsgSummary, YfError> {
    let root: V10Result =
        quotesummary::fetch_module_result(client, symbol, "esgScores", "esg", options).await?;

    Ok(map_esg_scores(root))
}

fn map_esg_scores(root: V10Result) -> EsgSummary {
    let Some(esg) = root.esg_scores else {
        return EsgSummary {
            scores: None,
            involvement: Vec::new(),
        };
    };

    let score = |value: Option<f64>| value.and_then(decimal_from_f64);
    let raw = |value: &WireValue<RawNum<f64>>| value.as_ref().and_then(|score| score.raw);

    // Map to paft types: paft::fundamentals::EsgScores now has only environmental/social/governance.
    let scores = EsgScores {
        environmental: score(raw(&esg.environment_score)),
        social: score(raw(&esg.social_score)),
        governance: score(raw(&esg.governance_score)),
    };

    // Collect involvement booleans as individual entries with simple categories.
    let mut involvement: Vec<EsgInvolvement> = Vec::new();
    let mut push_flag = |name: &str, val: Option<bool>| {
        let Some(val) = val else {
            return;
        };
        if val {
            involvement.push(EsgInvolvement {
                category: name.to_string(),
                score: None,
            });
        }
    };
    push_flag("adult", esg.adult);
    push_flag("alcoholic", esg.alcoholic);
    push_flag("animal_testing", esg.animal_testing);
    push_flag("catholic", esg.catholic);
    push_flag("controversial_weapons", esg.controversial_weapons);
    push_flag("small_arms", esg.small_arms);
    push_flag("fur_leather", esg.fur_leather);
    push_flag("gambling", esg.gambling);
    push_flag("gmo", esg.gmo);
    push_flag("military_contract", esg.military_contract);
    push_flag("nuclear", esg.nuclear);
    push_flag("palm_oil", esg.palm_oil);
    push_flag("pesticides", esg.pesticides);
    push_flag("thermal_coal", esg.thermal_coal);
    push_flag("tobacco", esg.tobacco);

    // Return scores together with involvement in a single summary
    EsgSummary {
        scores: Some(scores),
        involvement,
    }
}
