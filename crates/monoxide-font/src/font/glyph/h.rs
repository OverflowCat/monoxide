use monoxide_script::prelude::*;

use crate::InputContext;
use crate::font::dir::Alignment;
use crate::font::glyph::n::NShape;
use crate::font::shape::Rect;

pub fn h(cx: &InputContext) -> Glyph {
    let_settings! { { cap } = cx.settings(); }

    Glyph::builder()
        .outlines(NShape::from_settings(cx.settings()).with_pipe_height(cap))
        .build()
}

pub fn h_cap(cx: &InputContext) -> Glyph {
    let_settings! { { cap, sbl, sbr, stw } = cx.settings(); }

    let left_pipe = Rect::new((sbl, 0.), (sbl, cap))
        .aligned(Alignment::Left)
        .stroked(stw);

    let right_pipe = Rect::new((sbr, 0.), (sbr, cap))
        .aligned(Alignment::Right)
        .stroked(stw);
    let cross_y = cap / 2.;
    let crossbar = Rect::new((sbl, cross_y), (sbr, cross_y)).stroked(stw);

    Glyph::builder()
        .outline(left_pipe)
        .outline(right_pipe)
        .outline(crossbar)
        .build()
}
