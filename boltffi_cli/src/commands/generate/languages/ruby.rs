use std::path::Path;

use boltffi_bindgen::render::ruby::{RubyEmitter, RubyLowerer};

use crate::{
    cli::{CliError, Result},
    commands::generate::generator::{GenerateRequest, LanguageGenerator, ScanPointerWidth},
    config::Target,
};

#[cfg(test)]
use crate::commands::generate::generator::SourceCrate;

pub struct RubyGenerator;

impl RubyGenerator {
    #[cfg(test)]
    pub(crate) fn generate_from_source_directory(
        config: &crate::config::Config,
        output_override: Option<std::path::PathBuf>,
        source_directory: &Path,
        crate_name: &str,
    ) -> Result<()> {
        let request = GenerateRequest::new(
            config,
            output_override,
            SourceCrate::new(source_directory, crate_name),
        );

        Self::generate(&request)
    }

    fn copy_source_crate(source: &Path, destination: &Path, output_directory: &Path) -> Result<()> {
        if destination.exists() {
            std::fs::remove_dir_all(destination).map_err(|source| CliError::CommandFailed {
                command: format!("remove existing vendored Ruby crate: {source}"),
                status: None,
            })?;
        }
        std::fs::create_dir_all(destination).map_err(|source| CliError::CreateDirectoryFailed {
            path: destination.to_path_buf(),
            source,
        })?;

        let output_directory = output_directory.canonicalize().ok();
        Self::copy_source_crate_inner(source, destination, output_directory.as_deref())
    }

    fn copy_source_crate_inner(
        source: &Path,
        destination: &Path,
        output_directory: Option<&Path>,
    ) -> Result<()> {
        for entry in std::fs::read_dir(source).map_err(|source_error| CliError::ReadFailed {
            path: source.to_path_buf(),
            source: source_error,
        })? {
            let entry = entry.map_err(|source_error| CliError::ReadFailed {
                path: source.to_path_buf(),
                source: source_error,
            })?;
            let source_path = entry.path();
            let file_name = entry.file_name();
            let file_name_string = file_name.to_string_lossy();

            if matches!(file_name_string.as_ref(), ".git" | "target") {
                continue;
            }

            if output_directory
                .and_then(|output| source_path.canonicalize().ok().map(|path| path == output))
                .unwrap_or(false)
            {
                continue;
            }

            let destination_path = destination.join(&file_name);
            let file_type = entry.file_type().map_err(|source| CliError::ReadFailed {
                path: source_path.clone(),
                source,
            })?;

            if file_type.is_dir() {
                std::fs::create_dir_all(&destination_path).map_err(|source| {
                    CliError::CreateDirectoryFailed {
                        path: destination_path.clone(),
                        source,
                    }
                })?;
                Self::copy_source_crate_inner(&source_path, &destination_path, output_directory)?;
            } else if file_type.is_file() {
                std::fs::copy(&source_path, &destination_path).map_err(|source| {
                    CliError::CopyFailed {
                        from: source_path.clone(),
                        to: destination_path,
                        source,
                    }
                })?;
            }
        }
        Ok(())
    }
}

impl LanguageGenerator for RubyGenerator {
    const TARGET: Target = Target::Ruby;

    fn generate(request: &GenerateRequest<'_>) -> Result<()> {
        if !request.config().is_ruby_enabled() {
            return Err(CliError::CommandFailed {
                command: "targets.ruby.enabled = false".to_string(),
                status: None,
            });
        }

        let output_directory = request
            .output_override()
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| request.config().ruby_output());
        request.ensure_output_directory(&output_directory)?;

        let lowered_crate = request.lowered_crate(ScanPointerWidth::Flexible)?;
        let module =
            RubyLowerer::new(&lowered_crate.ffi_contract, &lowered_crate.abi_contract).lower();
        let crate_stem = module.crate_stem.clone();
        let config_package = &request.config().package;
        let sources = RubyEmitter::new(
            request.config().ruby_ractor_safe(),
            request.config().ruby_gem_name(),
            config_package.description.clone(),
            config_package.license.clone(),
            config_package.repository.clone(),
        )
        .emit(&module);

        for file in &sources.files {
            let path = output_directory.join(&file.relative_path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|source| {
                    CliError::CreateDirectoryFailed {
                        path: parent.to_path_buf(),
                        source,
                    }
                })?;
            }
            request.write_output(&path, &file.contents)?;
        }

        let vendored_crate = output_directory.join("ext").join(crate_stem).join("crate");
        Self::copy_source_crate(
            request.source_crate().source_directory(),
            &vendored_crate,
            &output_directory,
        )?;

        Ok(())
    }
}
