use tuimux::ui::log::write_log_file;

fn main() -> anyhow::Result<()> {
    tuimux::run()?;
    write_log_file(&format!("App ended"))?;
    Ok(())
}
