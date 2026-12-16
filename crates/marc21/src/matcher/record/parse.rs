use std::cell::RefCell;

use bstr::ByteSlice;
use winnow::combinator::{
    alt, delimited, preceded, repeat, terminated,
};
use winnow::prelude::*;

use crate::matcher::RecordMatcher;
use crate::matcher::field::parse::{
    parse_field_matcher, parse_field_matcher_negatable,
};
use crate::matcher::leader::parse::parse_leader_matcher;
use crate::matcher::record::MatcherKind;
use crate::matcher::shared::ws0;

pub(crate) fn parse_record_matcher(
    i: &mut &[u8],
) -> ModalResult<RecordMatcher> {
    ws0(alt((
        parse_composite_matcher,
        parse_leader_matcher.map(MatcherKind::Leader),
        parse_field_matcher.map(MatcherKind::Field),
        parse_group_matcher,
        parse_not_matcher,
    )))
    .with_taken()
    .map(|(kind, input)| RecordMatcher {
        kind,
        input: Some(input.to_str_lossy().to_string()),
    })
    .parse_next(i)
}

thread_local! {
    pub static GROUP_LEVEL: RefCell<u16> = const { RefCell::new(0) };
}

fn group_level_incr(i: &mut &[u8]) -> ModalResult<()> {
    GROUP_LEVEL.with(|level| {
        *level.borrow_mut() += 1;

        if *level.borrow() > 12 {
            Err(winnow::error::ParserError::from_input(i))
        } else {
            Ok(())
        }
    })
}

fn group_level_decr() {
    GROUP_LEVEL.with(|level| *level.borrow_mut() -= 1);
}

pub(crate) fn parse_group_matcher(
    i: &mut &[u8],
) -> ModalResult<MatcherKind> {
    delimited(
        terminated(ws0('('), group_level_incr),
        alt((
            parse_composite_matcher,
            parse_leader_matcher.map(MatcherKind::Leader),
            parse_field_matcher.map(MatcherKind::Field),
            parse_group_matcher,
            parse_not_matcher,
        )),
        ws0(')').map(|_| group_level_decr),
    )
    .map(|m| MatcherKind::Group(Box::new(m)))
    .parse_next(i)
}

pub(crate) fn parse_not_matcher(
    i: &mut &[u8],
) -> ModalResult<MatcherKind> {
    preceded(
        ws0('!'),
        alt((
            parse_group_matcher,
            parse_field_matcher_negatable.map(MatcherKind::Field),
        )),
    )
    .map(|m| MatcherKind::Not(Box::new(m)))
    .parse_next(i)
}

#[cfg_attr(feature = "perf-inline", inline(always))]
pub(crate) fn parse_composite_matcher(
    i: &mut &[u8],
) -> ModalResult<MatcherKind> {
    alt((parse_composite_or_matcher, parse_composite_and_matcher))
        .parse_next(i)
}

pub(crate) fn parse_composite_and_matcher(
    i: &mut &[u8],
) -> ModalResult<MatcherKind> {
    let atom = |i: &mut &[u8]| -> ModalResult<MatcherKind> {
        ws0(alt((
            parse_leader_matcher.map(MatcherKind::Leader),
            parse_field_matcher.map(MatcherKind::Field),
            parse_group_matcher,
            parse_not_matcher,
        )))
        .parse_next(i)
    };

    (atom, repeat(1.., preceded(ws0("&&"), atom)))
        .map(|(head, tail): (_, Vec<_>)| {
            tail.into_iter().fold(head, |prev, next| prev & next)
        })
        .parse_next(i)
}

pub(crate) fn parse_composite_or_matcher(
    i: &mut &[u8],
) -> ModalResult<MatcherKind> {
    let atom = |i: &mut &[u8]| -> ModalResult<MatcherKind> {
        ws0(alt((
            parse_composite_and_matcher,
            parse_leader_matcher.map(MatcherKind::Leader),
            parse_field_matcher.map(MatcherKind::Field),
            parse_group_matcher,
            parse_not_matcher,
        )))
        .parse_next(i)
    };

    (atom, repeat(1.., preceded(ws0("||"), atom)))
        .map(|(head, tail): (_, Vec<_>)| {
            tail.into_iter().fold(head, |prev, next| prev | next)
        })
        .parse_next(i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::TestResult;
    use crate::matcher::field::control::{
        ComparisonMatcher, ControlFieldMatcher,
    };
    use crate::matcher::field::data::DataFieldMatcher;
    use crate::matcher::field::exists::ExistsMatcher;
    use crate::matcher::shared::{
        BooleanOp, ComparisonOperator, Quantifier, Value,
    };
    use crate::matcher::{
        FieldMatcher, IndicatorMatcher, LeaderMatcher, SubfieldMatcher,
        TagMatcher,
    };

    #[test]
    fn test_parse_not_matcher() -> TestResult {
        macro_rules! parse_success {
            ($i:expr, $o:expr) => {
                assert_eq!(
                    parse_not_matcher.parse($i.as_bytes()).unwrap(),
                    MatcherKind::Not(Box::new($o))
                );
            };
        }

        parse_success!(
            "!075{ b == 'p' && 2 == 'gndgen' }",
            MatcherKind::Field(FieldMatcher::Data(DataFieldMatcher {
                quantifier: Quantifier::Any,
                tag_matcher: TagMatcher::new("075")?,
                indicator_matcher: IndicatorMatcher::None,
                matcher: SubfieldMatcher::new(
                    "b == 'p' && 2 == 'gndgen'"
                )?
            }))
        );

        parse_success!(
            "!(075{ b == 'p' && 2 == 'gndgen' })",
            MatcherKind::Group(Box::new(MatcherKind::Field(
                FieldMatcher::Data(DataFieldMatcher {
                    quantifier: Quantifier::Any,
                    tag_matcher: TagMatcher::new("075")?,
                    indicator_matcher: IndicatorMatcher::None,
                    matcher: SubfieldMatcher::new(
                        "b == 'p' && 2 == 'gndgen'"
                    )?
                })
            )))
        );

        // see https://github.com/deutsche-nationalbibliothek/marc21-rs/issues/503
        parse_success!(
            "!(245/*? && 650/*?)",
            MatcherKind::Group(Box::new(MatcherKind::Composite {
                lhs: Box::new(MatcherKind::Field(
                    FieldMatcher::Exists(ExistsMatcher {
                        tag_matcher: TagMatcher::new("245").unwrap(),
                        indicator_matcher: IndicatorMatcher::Wildcard,
                        subfield_matcher: None,
                        negated: false
                    })
                )),
                op: BooleanOp::And,
                rhs: Box::new(MatcherKind::Field(
                    FieldMatcher::Exists(ExistsMatcher {
                        tag_matcher: TagMatcher::new("650").unwrap(),
                        indicator_matcher: IndicatorMatcher::Wildcard,
                        subfield_matcher: None,
                        negated: false
                    })
                )),
            }))
        );

        Ok(())
    }

    #[test]
    fn test_parse_record_matcher() -> TestResult {
        macro_rules! parse_success {
            ($i:expr, $kind:expr) => {
                assert_eq!(
                    parse_record_matcher.parse($i.as_bytes()).unwrap(),
                    RecordMatcher {
                        kind: $kind,
                        input: Some($i.into())
                    }
                );
            };
        }

        // see https://github.com/deutsche-nationalbibliothek/marc21-rs/issues/503
        parse_success!(
            "(245/*? || 650/*?) && 001 == \"x\"",
            MatcherKind::Composite {
                lhs: Box::new(MatcherKind::Group(Box::new(
                    MatcherKind::Composite {
                        lhs: Box::new(MatcherKind::Field(
                            FieldMatcher::Exists(ExistsMatcher {
                                tag_matcher: TagMatcher::new("245")
                                    .unwrap(),
                                indicator_matcher:
                                    IndicatorMatcher::Wildcard,
                                subfield_matcher: None,
                                negated: false
                            })
                        )),
                        op: BooleanOp::Or,
                        rhs: Box::new(MatcherKind::Field(
                            FieldMatcher::Exists(ExistsMatcher {
                                tag_matcher: TagMatcher::new("650")
                                    .unwrap(),
                                indicator_matcher:
                                    IndicatorMatcher::Wildcard,
                                subfield_matcher: None,
                                negated: false
                            })
                        )),
                    }
                ))),
                op: BooleanOp::And,
                rhs: Box::new(MatcherKind::Field(
                    FieldMatcher::Control(
                        ControlFieldMatcher::Comparison(
                            ComparisonMatcher {
                                tag_matcher: TagMatcher::new("001")
                                    .unwrap(),
                                range: None,
                                operator: ComparisonOperator::Eq,
                                value: Value::String(b"x".into())
                            }
                        )
                    )
                )),
            }
        );

        // see https://github.com/deutsche-nationalbibliothek/marc21-rs/issues/503
        parse_success!(
            "001 == \"x\" && (245/*? || 650/*?)",
            MatcherKind::Composite {
                lhs: Box::new(MatcherKind::Field(
                    FieldMatcher::Control(
                        ControlFieldMatcher::Comparison(
                            ComparisonMatcher {
                                tag_matcher: TagMatcher::new("001")
                                    .unwrap(),
                                range: None,
                                operator: ComparisonOperator::Eq,
                                value: Value::String("x".into()),
                            }
                        )
                    )
                )),
                op: BooleanOp::And,
                rhs: Box::new(MatcherKind::Group(Box::new(
                    MatcherKind::Composite {
                        lhs: Box::new(MatcherKind::Field(
                            FieldMatcher::Exists(ExistsMatcher {
                                tag_matcher: TagMatcher::new("245")
                                    .unwrap(),
                                indicator_matcher:
                                    IndicatorMatcher::Wildcard,
                                subfield_matcher: None,
                                negated: false
                            })
                        )),
                        op: BooleanOp::Or,
                        rhs: Box::new(MatcherKind::Field(
                            FieldMatcher::Exists(ExistsMatcher {
                                tag_matcher: TagMatcher::new("650")
                                    .unwrap(),
                                indicator_matcher:
                                    IndicatorMatcher::Wildcard,
                                subfield_matcher: None,
                                negated: false
                            })
                        )),
                    }
                ))),
            }
        );

        // see https://github.com/deutsche-nationalbibliothek/marc21-rs/issues/503
        parse_success!(
            "(ldr.type == \"a\" || ldr.type == \"t\") && 650/*?",
            MatcherKind::Composite {
                lhs: Box::new(MatcherKind::Group(Box::new(
                    MatcherKind::Composite {
                        lhs: Box::new(MatcherKind::Leader(
                            LeaderMatcher::new("ldr.type == \"a\"")
                                .unwrap()
                        )),
                        op: BooleanOp::Or,
                        rhs: Box::new(MatcherKind::Leader(
                            LeaderMatcher::new("ldr.type == \"t\"")
                                .unwrap()
                        ))
                    }
                ))),
                op: BooleanOp::And,
                rhs: Box::new(MatcherKind::Field(
                    FieldMatcher::Exists(ExistsMatcher {
                        tag_matcher: TagMatcher::new("650").unwrap(),
                        indicator_matcher: IndicatorMatcher::Wildcard,
                        subfield_matcher: None,
                        negated: false
                    })
                ))
            }
        );

        Ok(())
    }
}
