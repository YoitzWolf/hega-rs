use std::collections::HashMap;
use std::fs::{read_to_string, File};
use std::hash::{Hash, Hasher};
use std::io::{BufRead, Read};
use std::path::Path;
use clap::{Parser, *, Subcommand};
use serde::{Deserialize, Serialize};
use crate::anlz::ParticleFilter;

#[derive(
    doku::Document, Serialize, Deserialize, Clone, Debug, Default, ValueEnum
)]
pub enum AcceptedTypes {
    #[default]
    EPOS,
    UrQmdF19,
    PHQMD,
    QGSM,
    HepMC
}

#[derive(
    doku::Document, Serialize, Deserialize, Clone, Debug, PartialEq
)]
pub struct CrossSectionConfig {
    pub particles: Vec<String>,
    pub angles: (f64, f64),
    pub n: usize
}

impl Eq for CrossSectionConfig {}

impl Hash for CrossSectionConfig {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.angles.0.to_bits().hash(state);
        self.angles.1.to_bits().hash(state);
        self.n.hash(state);
    }
}

#[derive(
    doku::Document, Serialize, Deserialize, Clone, Debug, PartialEq, Eq
)]
pub enum CalcTarget {
    Statistics  ,
    Distribution, //{config: String},
    ParticleList{
        // names: Vec<String>,
        filters: Vec<ParticleFilter>
    }, //{config: String},
    Multiplicity, //{config: String}
    // CrossSection(CrossSectionConfig)
}

// #[derive(
//     doku::Document, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq, Hash
// )]
// pub enum CalcMode {
//     /// final result checkout
//     #[default]
//     Default,
//     /// calculate checkout to each timestep.
//     ///
//     /// will cause error, if tryed to used with
//     /// non-history format (ROOT).
//     ///
//     /// timesteps calculated as times, where no changes occured, i.e.
//     /// no decays, no collision, borning or annigilating particles.
//     InTime
// }

#[derive(doku::Document, Serialize, Deserialize, Clone, Debug)]
pub enum FileArg {
    WithFiles {
        files: Vec<String>,
    },

    WithListFile {
        file: String,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub enum CliSubcommand {
    /// Generate config file with preference description in toml format
    GeneratePrefs {
        #[clap(short, long, default_value="hega_cfg.toml")]
        into_file: String
    },
    /// Load config file in toml format
    LoadPrefs{
        #[clap(short, long, default_value="hega_cfg.toml")]
        from_file: String
    },
}

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
pub struct CliArgs {
    #[command(subcommand)]
    pub cmd: CliSubcommand,
    #[clap(short, long, default_value = "hega-out.csv")]
    pub out: String,
}


#[derive(doku::Document, Serialize, Deserialize, Clone, Debug)]
pub struct Args {
    /// Type of file
    pub ftype: AcceptedTypes,

    /// List of calculation targets
    pub target: Vec<CalcTarget>,

    /// input file configuration
    pub with_file: FileArg,

    /// output file suffix
    pub o: String,

    /// impact parameter filter
    pub impact_filter: Option<[f64; 2]>,
}

impl Args {
    pub fn filenames(&self) -> Vec<String> {
        match &self.with_file {
            FileArg::WithFiles { files } => { files.clone() }
            FileArg::WithListFile { file } => {
                read_to_string(Path::new(&file)).unwrap().lines().map(
                    |line| line.to_string()
                ).collect()
            }
        }
    }
}