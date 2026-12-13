// Copyright 2025 the Vello Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

#[cfg(feature = "multithreading")]
pub(crate) mod multi_threaded;
pub(crate) mod single_threaded;

use crate::RasterizerSettings;
use crate::kurbo::{Affine, BezPath, Rect, Stroke};
use crate::peniko::{BlendMode, Fill};
use core::fmt::Debug;
use vello_common::draw::Clip;
use vello_common::encode::EncodedPaint;
use vello_common::filter::FilterData;
use vello_common::mask::OwnedMask;
use vello_common::paint::{ImageResolver, PaintHandle};
use vello_common::pixmap::PixmapMut;

pub(crate) trait Dispatcher: Debug + Send {
    /// Whether this dispatcher can render filter layers.
    ///
    /// Filters change the coordinate space layer content is recorded in, so a dispatcher that
    /// cannot render them must have the filter dropped before the layer is pushed, not after.
    fn supports_filters(&self) -> bool {
        true
    }

    /// Filter the content already recorded into the active layer, clipped to `clip`.
    ///
    /// See [`RenderContext::apply_backdrop_filter`](crate::RenderContext::apply_backdrop_filter).
    fn apply_backdrop_filter(&mut self, _clip: Clip<'_>, _filter_data: FilterData) {
        log::error!("backdrop filters are not supported by this dispatcher; skipping it");
    }

    fn has_layers(&self) -> bool;
    fn fill_path(
        &mut self,
        path: &BezPath,
        fill_rule: Fill,
        transform: Affine,
        paint: PaintHandle,
        blend_mode: BlendMode,
        aliasing_threshold: Option<u8>,
        mask: Option<OwnedMask>,
    );
    fn stroke_path(
        &mut self,
        path: &BezPath,
        stroke: &Stroke,
        transform: Affine,
        paint: PaintHandle,
        blend_mode: BlendMode,
        aliasing_threshold: Option<u8>,
        mask: Option<OwnedMask>,
    );
    /// Fill a pixel-aligned rectangle with `paint`.
    fn fill_rect_fast(
        &mut self,
        rect: &Rect,
        paint: PaintHandle,
        blend_mode: BlendMode,
        mask: Option<OwnedMask>,
    );
    fn push_clip_path(
        &mut self,
        path: &BezPath,
        fill_rule: Fill,
        transform: Affine,
        aliasing_threshold: Option<u8>,
    );
    fn push_clip_rect(&mut self, rect: &Rect);
    fn pop_clip(&mut self);
    fn push_layer(
        &mut self,
        clip_path: Option<&BezPath>,
        fill_rule: Fill,
        clip_transform: Affine,
        blend_mode: BlendMode,
        opacity: f32,
        aliasing_threshold: Option<u8>,
        mask: Option<OwnedMask>,
        filter_data: Option<FilterData>,
    );
    fn pop_layer(&mut self);
    fn reset(&mut self, width: u16, height: u16);
    fn flush(&mut self);
    fn rasterize(
        &self,
        target: PixmapMut<'_>,
        scene_width: u16,
        scene_height: u16,
        settings: RasterizerSettings,
        encoded_paints: &[EncodedPaint],
        image_resolver: &dyn ImageResolver,
    );
    fn is_multi_threaded(&self) -> bool;
    fn root_transform(&self) -> Affine;
}
