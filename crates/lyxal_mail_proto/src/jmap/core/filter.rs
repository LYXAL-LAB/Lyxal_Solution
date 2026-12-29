// SPDX-License-Identifier: AGPL-3.0-only

//! Filtre d'un `/query` (RFC 8620 §5.5) : arbre d'opérateurs `AND`, `OR`, `NOT` et de conditions
//! propres au type, rangé en ordre postfixe. La lecture et l'évaluation n'ont pas de récursion.

use serde_json::{Map, Value};

use super::error::{MethodError, MethodErrorKind};
use super::MAX_JSON_DEPTH;

/// Opérateurs et conditions au plus dans un filtre.
pub const MAX_FILTER_STEPS: usize = 1_000;

/// Opérateur d'un filtre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterOperator {
    /// Toutes les conditions.
    And,
    /// Une condition au moins.
    Or,
    /// Aucune condition.
    Not,
}

/// Pas d'un filtre postfixe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilterStep<C> {
    /// Condition.
    Condition(C),
    /// Opérateur appliqué aux `count` derniers résultats (0 possible).
    Operator {
        /// Opérateur.
        operator: FilterOperator,
        /// Nombre d'opérandes.
        count: usize,
    },
}

/// Filtre lu : un pas au moins, et exactement un résultat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filter<C> {
    steps: Vec<FilterStep<C>>,
}

struct Open {
    operator: FilterOperator,
    count: usize,
    conditions: std::vec::IntoIter<Value>,
}

impl<C> Filter<C> {
    /// Lit un filtre ; `condition` lit une condition du type.
    ///
    /// # Errors
    ///
    /// * `invalidArguments` pour un filtre mal formé ;
    /// * `unsupportedFilter` au-delà de [`MAX_FILTER_STEPS`] pas ou de 32 niveaux ;
    /// * les erreurs de `condition`.
    pub fn parse(
        filter: Value,
        condition: impl Fn(Map<String, Value>) -> Result<C, MethodError>,
    ) -> Result<Self, MethodError> {
        let invalid = || MethodError::invalid_arguments(["filter"]);
        let mut steps = Vec::new();
        let mut open: Vec<Open> = Vec::new();
        let mut next = Some(filter);
        loop {
            if let Some(value) = next.take() {
                let Value::Object(mut object) = value else {
                    return Err(invalid());
                };
                if steps.len() + open.len() >= MAX_FILTER_STEPS || open.len() >= MAX_JSON_DEPTH {
                    return Err(MethodErrorKind::UnsupportedFilter.into());
                }
                match object.remove("operator") {
                    None => steps.push(FilterStep::Condition(condition(object)?)),
                    Some(operator) => {
                        let operator = match operator.as_str() {
                            Some("AND") => FilterOperator::And,
                            Some("OR") => FilterOperator::Or,
                            Some("NOT") => FilterOperator::Not,
                            _ => return Err(invalid()),
                        };
                        let Some(Value::Array(conditions)) = object.remove("conditions") else {
                            return Err(invalid());
                        };
                        if !object.is_empty() {
                            return Err(invalid());
                        }
                        open.push(Open {
                            operator,
                            count: conditions.len(),
                            conditions: conditions.into_iter(),
                        });
                    }
                }
            }
            let Some(innermost) = open.last_mut() else {
                return Ok(Self { steps });
            };
            next = innermost.conditions.next();
            if next.is_none() {
                steps.push(FilterStep::Operator {
                    operator: innermost.operator,
                    count: innermost.count,
                });
                open.pop();
            }
        }
    }

    /// Pas du filtre, opérandes avant leur opérateur.
    pub fn steps(&self) -> &[FilterStep<C>] {
        &self.steps
    }

    /// Vrai si l'objet que `matches` sait comparer à une condition passe le filtre.
    pub fn matches(&self, matches: impl Fn(&C) -> bool) -> bool {
        let mut results: Vec<bool> = Vec::new();
        for step in &self.steps {
            let result = match step {
                FilterStep::Condition(condition) => matches(condition),
                FilterStep::Operator { operator, count } => {
                    let from = results.len().saturating_sub(*count);
                    let mut operands = results.drain(from..);
                    match operator {
                        FilterOperator::And => operands.all(|result| result),
                        FilterOperator::Or => operands.any(|result| result),
                        FilterOperator::Not => !operands.any(|result| result),
                    }
                }
            };
            results.push(result);
        }
        results.pop().unwrap_or(false)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::Fields;
    use serde_json::json;

    fn parse(filter: Value) -> Result<Filter<u64>, MethodErrorKind> {
        Filter::parse(filter, |object| {
            let mut fields = Fields::new(object);
            let value = fields.required("is");
            fields.arguments(value)
        })
        .map_err(|error| error.kind)
    }

    fn matches(filter: Value, value: u64) -> bool {
        parse(filter).unwrap().matches(|wanted| *wanted == value)
    }

    #[test]
    fn evalue_les_operateurs() {
        let one_or_two = json!({"operator": "OR", "conditions": [{"is": 1}, {"is": 2}]});
        assert!(matches(one_or_two.clone(), 2));
        assert!(!matches(one_or_two.clone(), 3));
        let neither = json!({"operator": "NOT", "conditions": [{"is": 1}, {"is": 2}]});
        assert!(!matches(neither.clone(), 1));
        assert!(matches(neither.clone(), 3));
        let both = json!({"operator": "AND", "conditions": [one_or_two, {"is": 2}]});
        assert!(matches(both.clone(), 2));
        assert!(!matches(both, 1));
        for (operator, expected) in [("AND", true), ("OR", false), ("NOT", true)] {
            let empty = json!({"operator": operator, "conditions": []});
            assert_eq!(matches(empty, 1), expected, "{operator}");
        }
    }

    #[test]
    fn range_les_operandes_avant_l_operateur() {
        let filter = parse(json!({"operator": "AND", "conditions": [
            {"is": 1}, {"operator": "NOT", "conditions": [{"is": 2}]}
        ]}))
        .unwrap();
        assert_eq!(
            filter.steps(),
            [
                FilterStep::Condition(1),
                FilterStep::Condition(2),
                FilterStep::Operator {
                    operator: FilterOperator::Not,
                    count: 1
                },
                FilterStep::Operator {
                    operator: FilterOperator::And,
                    count: 2
                },
            ]
        );
    }

    #[test]
    fn refuse_les_filtres_mal_formes_ou_trop_grands() {
        for bad in [
            json!(1),
            json!({"is": "x"}),
            json!({"operator": "XOR", "conditions": []}),
            json!({"operator": "AND"}),
            json!({"operator": "AND", "conditions": [1]}),
            json!({"operator": "AND", "conditions": [], "is": 1}),
        ] {
            assert_eq!(
                parse(bad.clone()),
                Err(MethodErrorKind::InvalidArguments),
                "{bad}"
            );
        }
        let wide =
            |count: usize| json!({"operator": "OR", "conditions": vec![json!({"is": 1}); count]});
        assert!(parse(wide(999)).is_ok());
        assert_eq!(parse(wide(1_000)), Err(MethodErrorKind::UnsupportedFilter));
        let deep = (0..40).fold(
            json!({"is": 1}),
            |inner, _| json!({"operator": "AND", "conditions": [inner]}),
        );
        assert_eq!(parse(deep), Err(MethodErrorKind::UnsupportedFilter));
    }
}
