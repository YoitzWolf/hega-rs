use std::f64::consts::PI;
use serde::{Deserialize, Serialize};
use crate::anlz::{HEPEvent, ParticleListCompiler, StandardCriteria, StandardDistributionCriteriaDefiner, StandardDistributionCriteriaDefinerBlueprint};
use crate::cli::*;


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistrConfig {
    criteria: StandardDistributionCriteriaDefinerBlueprint,
    min: f64,
    max: f64,
    n: usize,
    particle: Option<String>
}

impl DistrConfig {
    pub fn new(criteria: StandardDistributionCriteriaDefinerBlueprint,
               min: f64,
               max: f64,
               n: usize,
               particle: Option<String>) -> Self {
        Self {
            criteria,
            min,
            max,
            n,
            particle
        }

    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetConf {
    pub statistics: Vec<StandardCriteria>,
    pub particle_list: Vec<String>,
    pub distribution: Vec<DistrConfig>,
}

impl TargetConf {
    pub fn new(path: String) -> Result<TargetConf, toml::de::Error> {
        toml::from_str(&std::fs::read_to_string(path).expect("Failed to read config file"))
    }
}

#[test]
fn serialization() {
    const DEG_MIN: f64 = 0.0;
    const DEG_MAX: f64 = (PI + PI) / 360.0;
    const DEG_CNT: usize = 360;

    const NU_MIN: f64 = -30.0;
    const NU_MAX: f64 = 30.0;
    const NU_CNT: usize = 2000;
    let t = TargetConf{
        statistics: vec![
                StandardCriteria::FinEnergy,
                StandardCriteria::ECharge,
                StandardCriteria::BCharge,
                StandardCriteria::LCharge,
                StandardCriteria::FinCnt,
                StandardCriteria::FinChargedCnt,
                StandardCriteria::PseudorapidityFilterCnt(-0.5, 0.5),
                StandardCriteria::PseudorapidityFilterCnt(-1.0, 1.0),
                StandardCriteria::PseudorapidityFilterCnt(-1.5, 1.5),
                StandardCriteria::PseudorapidityFilterCnt(3.5, 5.8),
                StandardCriteria::PseudorapidityFilterCnt(-5.8, -3.5),
                StandardCriteria::PseudorapidityFilterCnt(4.4, 5.8),
                StandardCriteria::PseudorapidityFilterCnt(-5.8, -4.4),
            ],
        particle_list: vec![
                "Proton".to_string(), "~Proton".to_string()
            ],
        distribution: vec![
                DistrConfig::new( StandardDistributionCriteriaDefinerBlueprint::PdirTheta, DEG_MIN, DEG_MAX, DEG_CNT, None ),
                DistrConfig::new( StandardDistributionCriteriaDefinerBlueprint::PNu, NU_MIN, NU_MAX, NU_CNT, None ),
                DistrConfig::new( StandardDistributionCriteriaDefinerBlueprint::PNu, NU_MIN, NU_MAX, NU_CNT, Some("Proton".to_string()) ),
            ],
    };
}