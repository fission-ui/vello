// Copyright 2025 the Vello Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Mapped staging uploads for texture data used while encoding a render.

use wgpu::{CommandEncoder, Device, Extent3d, Origin3d, Texture, TextureAspect};

/// Copy CPU texture data through a mapped staging buffer and into the render encoder.
///
/// WebGPU requires rows in buffer-to-texture copies to use a 256-byte aligned stride. The source
/// data accepted by `Queue::write_texture` may use a tighter stride, so pad each row while it is
/// copied into the mapped staging buffer.
pub(super) fn copy_from_mapped_staging(
    device: &Device,
    encoder: &mut CommandEncoder,
    texture: &Texture,
    origin: Origin3d,
    data: &[u8],
    bytes_per_row: u32,
    rows_per_image: u32,
    extent: Extent3d,
) {
    const ROW_ALIGNMENT: u32 = 256;

    let source_row_bytes = bytes_per_row as usize;
    let source_rows_per_image = rows_per_image.max(extent.height) as usize;
    let padded_bytes_per_row = bytes_per_row.div_ceil(ROW_ALIGNMENT) * ROW_ALIGNMENT;
    let padded_row_bytes = padded_bytes_per_row as usize;
    let depth = extent.depth_or_array_layers as usize;
    let source_len = source_row_bytes * source_rows_per_image * depth;
    debug_assert!(data.len() >= source_len);

    let buffer_size = padded_row_bytes * source_rows_per_image * depth;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Texture Upload Staging Buffer"),
        size: buffer_size as u64,
        usage: wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: true,
    });
    let mut mapped = buffer.slice(..).get_mapped_range_mut();
    if padded_row_bytes == source_row_bytes {
        mapped.copy_from_slice(&data[..buffer_size]);
    } else {
        let mut padded = alloc::vec![0; buffer_size];
        for layer in 0..depth {
            for row in 0..extent.height as usize {
                let source_offset = (layer * source_rows_per_image + row) * source_row_bytes;
                let destination_offset = (layer * source_rows_per_image + row) * padded_row_bytes;
                padded[destination_offset..destination_offset + source_row_bytes]
                    .copy_from_slice(&data[source_offset..source_offset + source_row_bytes]);
            }
        }
        mapped.copy_from_slice(&padded);
    }
    drop(mapped);
    buffer.unmap();

    encoder.copy_buffer_to_texture(
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_bytes_per_row),
                rows_per_image: Some(source_rows_per_image as u32),
            },
        },
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin,
            aspect: TextureAspect::All,
        },
        extent,
    );
}
