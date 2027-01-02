plugin_toolkit::instrument::bootstrap!();
use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("bazarr", plugin_toolkit::plugin_version!())
        .service(bazarr::BazarrServiceBackend::new("bazarr"))
        .serve()
}
