// Copyright 2026 the Vello Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// `feColorMatrix` operates on unpremultiplied colours. The final column of
// the SVG 4×5 matrix is added after multiplying by the RGBA coefficients.
fn apply_color_matrix(color: vec4<f32>, coefficients: mat4x4<f32>, bias: vec4<f32>) -> vec4<f32> {
    var unpremultiplied = vec4<f32>(0.0);
    if color.a > 0.0 {
        unpremultiplied = vec4<f32>(min(color.rgb / color.a, vec3<f32>(1.0)), color.a);
    }
    let out = clamp(coefficients * unpremultiplied + bias, vec4<f32>(0.0), vec4<f32>(1.0));
    return vec4<f32>(out.rgb * out.a, out.a);
}
