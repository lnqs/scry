# Image decode / scale / crop strategy

How decode jobs are scheduled, prefetched, and cached is covered in [image-loader-strategy.md](image-loader-strategy.md). This doc covers what each job does to pixels.

## Implementation

| Mode        | When                         | Pipeline                                                |
|-------------|------------------------------|---------------------------------------------------------|
| **Contain** | Fit zoom                     | `thumbnail_file(path, max_px, VIPS_SIZE_DOWN)`          |
| **Region**  | Original / manual zoom + pan | `from_file` → `resize(scale)` → `crop(viewport)` → sink |

`Image::new` always opens with `from_file` first for native width/height. That open is header-only until pixels are demanded. `Contain` then thumbnails from the path again (shrink-on-load), while `Region` reuses the same `VipsImage` for resize/crop.

## Reasoning

### Contain -> `thumbnail_file`

Fit only needs a downscaled whole-frame preview. `vips_thumbnail` combines load and resize so JPEG/WebP/PNG can shrink-on-load, which is typically several times faster and much lower peak memory than `from_file` + `resize` on large photos. Official libvips guidance is to prefer `thumbnail` for this case; `thumbnail_image` on an already-loaded image does not get those tricks and is documented as emergency-only.

### Region -> `from_file` + `resize` + `crop`

Zoom/pan needs an arbitrary scale and a viewport rectangle. We intentionally do not `thumbnail_file` the full scaled frame then crop:

- `thumbnail_file` always builds a thumbnail of the entire image at the target size. A later `crop` cannot push the viewport back into shrink-on-load; unused scaled pixels are still produced.
- Repeated `from_file` / `resize` / `crop` with the same arguments are covered by libvips's operation cache (see below).

Op order is scale then crop for code simplicity and data reuse from cache. libvips is demand-driven: with a sink on the cropped image, `resize` only requests the source region needed for the viewport (plus kernel padding), as long as no full decompression for that image format is required. By resizing first, the resized image can potentially be re-used from operation cache when another crop of that image is required and that data already loaded by previous operations.

`resize(1.0)` at Original is a cheap no-shrink edge case that shouldn't yield a relevant performance difference.

### libvips operation cache

libvips caches recent operations globally. Calling the same operation with the same arguments returns the previous result. That includes file loaders: a second `from_file` on the same path reuses the cached load rather than opening from disk again. Downstream ops such as `resize` and `crop` are cached the same way when their inputs and arguments match.

## References

- [libvips developer checklist](https://www.libvips.org/API/current/developer-checklist.html) — prefer `vips_thumbnail` for file thumbnails; avoid `thumbnail_image` when a path is available
- [How evaluation works](https://www.libvips.org/API/current/how-it-works.html) — demand-driven regions / partial images; operation cache
- [How libvips opens files](https://www.libvips.org/API/current/how-it-opens-files.html) — random vs sequential vs full decompress; loaders are cached
- [Resample / thumbnail](https://www.libvips.org/API/current/libvips-resample.html) — thumbnail combines load + resize for shrink-on-load
