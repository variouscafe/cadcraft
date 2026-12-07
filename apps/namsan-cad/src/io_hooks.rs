//! Wires the engine's file commands to `cadcraft-io` (the same hooks the web app installs).

use cadcraft_engine::cmd::file;

pub fn install() {
    file::set_io(file::IoHooks {
        read: |b, name| cadcraft_io::read(b, name).map_err(|e| e.to_string()),
        write: |d, name| cadcraft_io::write(d, name).map_err(|e| e.to_string()),
        plot: Some(|d, space, opts| cadcraft_io::plotter::plot(d, space, opts).map_err(|e| e.to_string())),
    });
    file::set_noted_io(file::NotedIo {
        write: |d, name| cadcraft_io::write_framed_noted(d, name, None).map_err(|e| e.to_string()),
        plot: |d, space, opts| cadcraft_io::plotter::plot_noted(d, space, opts).map_err(|e| e.to_string()),
    });
    file::set_image_decoder(|b| cadcraft_io::raster::decode(b).map_err(|e| e.to_string()));
    file::set_write_as(|d, name, o| {
        cadcraft_io::write_with(d, name, &cadcraft_io::SaveOptions { version: o.version, binary: o.binary }).map_err(|e| e.to_string())
    });
    cadcraft_engine::cmd::exchange::set_pdf_import(|bytes, options| cadcraft_io::pdf_read::read_json(bytes, options).map_err(|e| e.to_string()));
    file::set_entity_codec(file::EntityCodec { groups: cadcraft_io::entity_groups, entity: cadcraft_io::entity_from_groups });
    file::set_entity_sub_record(cadcraft_io::entity_sub_record);
    file::set_object_records(cadcraft_io::object_records);
    file::set_proxies_lost(cadcraft_io::proxies_lost);
    file::set_dwg_compat_lost(cadcraft_io::dwg_compat_lost);
    file::set_dwg_notes(cadcraft_io::dwg_notes);
}
