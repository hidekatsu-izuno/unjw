//! Image registration order and selection stay with the archive host.
use unjw_image::io;

pub(super) const fn services<T: 'static>() -> &'static [super::Service<T>] {
    &[
        service!([ImageIccCmyk], |l, _, _, _| io::link_icc_cmyk(l)),
        service!([ImageIccColor], |l, _, _, _| io::link_icc_color(l)),
        service!(
            [ImageBmpPixel, ImageBmpProfile, ImageConvertPixel],
            |l, _, _, _| io::link_bmp(l)
        ),
        service!([ImageCmyk], |l, _, _, _| io::link_cmyk(l)),
        service!([ImageIccData], |l, _, _, _| io::link_icc_data(l)),
        service!([ImageIccIdentify], |l, _, _, _| io::link_icc_identify(l)),
        service!([ImageIccEdit], |l, _, _, _| io::link_icc_edit(l)),
        service!([ImageIccPlan, ImageIccRow], |l, _, _, _| {
            io::link_plan(l)
        }),
        service!(
            [
                ImageGifFinish,
                ImageGifHeader,
                ImageGifMerge,
                ImageGifOutput,
                ImageGifStart,
                ImageGifTree,
                ImageMetadataStep,
                ImagePngColors,
                ImagePngTextOpen,
                ImageReaderFrame,
                ImageReaderOpen,
                ImageReaderRead,
                ImageSniff
            ],
            |l, _, _, _| io::link_reader(l)
        ),
        service!([ImagePngFields, ImagePngTextValue], |l, _, _, _| {
            io::link_png_text(l)
        }),
        service!([ImageJpegOptions], |l, _, _, _| io::link_jpeg(l)),
        service!([ImagePngSamples, ImagePngSamplesText], |l, _, _, _| {
            io::link_gray_png(l)
        }),
        service!([ImageDecode], |l, _, _, _| io::link_decoders(l)),
        service!([ImageEncode, ImageEncodeText], |l, _, _, _| {
            io::link_encoders(l)
        }),
    ]
}
