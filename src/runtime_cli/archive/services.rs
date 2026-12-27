//! One ordered registry for the CLI, native dependency discovery and the
//! const-evaluated launcher. Only the selected function pointers survive
//! in an application, including in debug builds of the launcher.
use super::*;
use super::{http, regex, url};

const fn groups<T: 'static>() -> [&'static [Service<T>]; 6] {
    [
        shared(),
        management::services(),
        image_io::services(),
        regex::services(),
        structured::services(),
        base::services(),
    ]
}

pub(in crate::runtime_cli) const SERVICE_COUNT: usize = {
    let groups = groups::<()>();
    let (mut i, mut n) = (0, 0);
    while i < groups.len() {
        n += groups[i].len();
        i += 1;
    }
    n
};

pub(in crate::runtime_cli) fn all<T: 'static>() -> impl Iterator<Item = Service<T>> {
    groups().into_iter().flatten().copied()
}

pub(in crate::runtime_cli) type Selected<T> = [Option<Service<T>>; SERVICE_COUNT];

pub(in crate::runtime_cli) const fn select<T: 'static>(plan: &[u8], offset: usize) -> Selected<T> {
    let groups = groups::<T>();
    let mut selected = [None; SERVICE_COUNT];
    let (mut g, mut slot) = (0, 0);
    while g < groups.len() {
        let mut i = 0;
        while i < groups[g].len() {
            if plan[offset + slot] != 0 {
                selected[slot] = Some(groups[g][i]);
            }
            i += 1;
            slot += 1;
        }
        g += 1;
    }
    selected
}

const fn shared<T: 'static>() -> &'static [Service<T>] {
    &[
        |l, r, _, e| request_context::link(l, r, e),
        |l, r, _, _| array_order::link(l, r),
        |l, _, _, _| array_wire::link(l),
        |l, r, _, _| http::link(l, r),
        |l, _, _, _| servlet_cookie::link(l),
        |l, r, _, _| language::link(l, r),
        |l, _, _, _| credential_permission::link(l),
        |l, _, _, _| property_permission::link(l),
        |l, _, _, _| printdoc::link(l),
        |l, _, _, _| jndildap::link(l),
        |l, _, _, _| ipp::link(l),
        |l, _, _, _| midi_file::link(l),
        |l, _, _, _| sampled::link(l),
        |l, _, _, _| jndiname::link(l),
        |l, _, _, _| socket_permission::link(l),
        |l, r, _, _| crate::runtime_cli::finalization::link_archive(l, r),
        |l, r, _, _| zip_input::link(l, r),
        |l, _, _, _| jar_manifest::link(l),
        |l, _, _, _| module_descriptor::link(l),
        |l, _, _, _| class_name::link(l),
        |l, r, _, _| array_classes::link(l, r),
        |l, r, w, _| stdin::link(l, r, w),
        |l, r, _, _| assertions::link(l, r),
        |l, _, _, _| uri::link(l),
        |l, r, _, _| rmi::link(l, r),
        |l, r, _, _| url::link(l, r),
        |l, r, _, _| locale::link(l, r),
        |l, _, _, _| string_case::link(l),
        |l, _, _, _| string_text::link(l),
        |l, r, _, _| string_intern::link(l, r),
        |l, _, _, _| string_replace::link(l),
        |l, _, _, _| string_tokenizer::link(l),
        |l, _, _, _| uuid::link(l),
        |l, _, _, _| break_iterator::link(l),
        |l, _, _, _| collator::link(l),
        |l, r, _, _| message_format::link(l, r),
        |l, r, _, _| formatter::link(l, r),
        |l, r, _, _| date_format::link(l, r),
        |l, r, _, _| sql_date_time::link(l, r),
        |l, r, _, _| calendar::link(l, r),
        |l, _, _, _| class_file::link(l),
        |l, r, _, _| legacy_time_zone::link(l, r),
        |l, _, _, _| chrono::link(l),
        |l, r, _, _| local_date::link(l, r),
        |l, r, _, _| properties::link(l, r),
        |l, _, _, _| serial_filter::link(l),
        |l, r, _, _| process::link(l, r),
        |l, r, _, _| references::link(l, r),
        |l, r, _, _| command_line::link(l, r),
        |l, r, _, _| compiler::link(l, r),
        |l, r, _, _| decoder::link(l, r),
        |l, r, _, _| form_url::link(l, r),
        |l, _, _, _| stream_tokenizer::link(l),
        |l, r, w, _| filesystem::link(l, r, w),
        |l, r, _, _| {
            crate::runtime_cli::datagrams::archive::link(l, move |value| r(value).nio_sockets())
        },
        |l, r, _, _| {
            crate::runtime_cli::datagrams::tcp::archive::link(l, move |value| {
                r(value).nio_sockets()
            })
        },
        |l, _, _, _| floating_parse::link(l),
        |l, _, _, _| instant::link(l),
        |l, r, _, _| zoned_date_time::link(l, r),
        |l, _, _, _| integer_parse::link(l),
        |l, r, _, _| stages::link(l, r),
        |l, _, _, _| base64::link(l),
        |l, r, _, _| kerberos::link(l, r),
        |l, _, _, _| catalog::link(l),
        |l, _, _, _| sasl::link(l),
        |l, r, _, _| fonts::link_hints(l, r),
        |l, _, _, _| awt_layout::link(l),
        |l, _, _, _| fonts::link(l),
        |l, _, _, _| big_decimal::link(l),
        |l, _, _, _| big_integer::link(l),
        |l, r, _, _| crypto::link(l, r),
        |l, r, _, _| stack_trace::link(l, r),
        |l, r, _, _| dynamic_classes::link_shared(l, r),
    ]
}
