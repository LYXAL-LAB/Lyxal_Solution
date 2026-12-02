/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9c du programme courrier) : porté de Stalwart `text-extract`
// (`src/ooxml/pptx.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::extract`, syntaxe de l'édition 2021, essais de Stalwart retirés.

use super::{
    chart::ChartValues,
    layout::LayoutText,
    load_rels,
    rels::{find_kind, find_sorted, sort_by_id, Rel, RelKind},
    text::RunText,
    Relations,
};
use crate::extract::{
    output::{Output, Separator},
    package::{Package, Span},
};

pub(super) fn extract(
    package: &mut Package<'_, '_>,
    relations: &mut Relations<'_>,
    rels: &mut Vec<Rel>,
    slides: &[Span],
    out: &mut Output<'_>,
) {
    sort_by_id(relations.arena, rels);
    for &slide in slides {
        if package.stopped(out) {
            return;
        }
        let Some(rel) = find_sorted(relations.arena, rels, slide, |kind| kind == RelKind::Slide)
        else {
            continue;
        };
        if !package.scan(
            relations.arena.get(rel.target),
            &mut RunText::default(),
            out,
        ) {
            continue;
        }
        out.separator(Separator::Newline);
        let mark = relations.arena.mark();
        if relations.load_children(package, rel.target, out) {
            relations.scan_children(package, ChartValues::All, out);
            scan_layout(package, relations, out);
        }
        relations.arena.rewind(mark);
    }
}

fn scan_layout(package: &mut Package<'_, '_>, relations: &mut Relations<'_>, out: &mut Output<'_>) {
    let Some(layout) = find_kind(relations.child_rels, RelKind::SlideLayout) else {
        return;
    };
    if package.stopped(out)
        || !package.scan(relations.arena.get(layout), &mut LayoutText::default(), out)
    {
        return;
    }
    out.separator(Separator::Newline);
    relations.nested_rels.clear();
    let Some(path) = relations.arena.push_rels_path(layout) else {
        return;
    };
    load_rels(
        package,
        relations.arena,
        relations.nested_rels,
        path,
        layout,
        relations.limit,
        out,
    );
    if let Some(master) = find_kind(relations.nested_rels, RelKind::SlideMaster) {
        if !package.stopped(out)
            && package.scan(relations.arena.get(master), &mut LayoutText::default(), out)
        {
            out.separator(Separator::Newline);
        }
    }
}
