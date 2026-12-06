use rayon::prelude::*;
use std::{collections::HashSet, f64::consts::PI, fmt::Debug, sync::Arc};
use std::collections::HashMap;
use serde::{Deserialize, Deserializer, Serialize};
use crate::cli::CrossSectionConfig;
use super::{fncs::*, impls};

use crate::fmt::{oscar::{OSCEposBlock, OSCEposDataFile}, phqmd::PHQMDDataFile};
use crate::fmt::decoder::{EposDictParticle, EposDict};

pub trait ScalarCriteria<'a, S, T>: Send + Sync//: PartialEq + Debug + Clone + Send
where T: Particle<Decoder = S> + 'static,
    // S: 'a
{
    fn get_criteria_value(&self, p: &T, dec: &S) -> f64;// Clone + Send + Sync + 'a;

    fn name(&self) -> String;
}

#[derive(Debug, PartialEq, Clone, serde::Serialize, serde::Deserialize)]
pub enum StandardCriteria {
    FinEnergy,
    ECharge,
    BCharge,
    LCharge,
    FinCnt,
    FinChargedCnt,
    ParticleIdCounter(i32),
    PseudorapidityFilterCnt(f64, f64),
}


impl<'a, S, T> ScalarCriteria<'a, S, T> for StandardCriteria
where T: Particle<Decoder = S> + 'static, {
    fn get_criteria_value(&self, p: &T, dec: &S) -> f64 {//+ Clone + Send + 'a{
        match self {
            StandardCriteria::FinEnergy => {
                        p.energy(dec)
                    },
            StandardCriteria::ECharge => {
                        p.e_charge(dec)
                    },
            StandardCriteria::BCharge => {
                        p.b_charge(dec)
                    },
            StandardCriteria::LCharge => {
                        p.l_charge(dec)
                    },
            StandardCriteria::FinCnt => {
                        if p.is_final(dec) {1.} else {0.}
                    },
            StandardCriteria::FinChargedCnt => {
                        if p.is_final(dec) && p.e_charge(dec) != 0. {1.} else {0.}
                    },
            StandardCriteria::PseudorapidityFilterCnt(mn, mx) => {
                        let pseudo = pseudorapidity(p.momentum(dec));
                        if p.e_charge(dec).abs() > 0.1 && (*mn <= pseudo && pseudo <= *mx) {
                            //println!(">>>{}", pseudo);
                            1.0
                        } else {
                            0.0
                        }
                    },
            StandardCriteria::ParticleIdCounter(cur_id) => {
                if p.code(&dec) == *cur_id {
                    1.0
                } else {
                    0.0
                }
            },
        }
    }

    fn name(&self) -> String {
        format!("{:?}", self)
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum VecCriteria {
    FinMomentum,
}

pub trait Filter<T> {
    fn passes(&self, probe: &T) -> bool;
}

#[derive(doku::Document, Serialize, Deserialize, Clone, Debug, Hash)]
pub struct EqFilter<T: PartialEq> {
    pub original: T
}

impl<T: PartialEq> PartialEq<Self> for EqFilter<T> {
    fn eq(&self, other: &Self) -> bool {
        self.original == other.original
    }
}

impl<T: PartialEq> Eq for EqFilter<T> {}

impl<T: PartialEq> Filter<T> for EqFilter<T> {
    fn passes(&self, probe: &T) -> bool {
        probe == &self.original
    }
}

#[derive(doku::Document, Serialize, Deserialize, Clone, Debug, PartialEq, Hash)]
pub struct DiapasonFilter<T: PartialEq> {
    pub from: T,
    pub to: T
}

impl<T: PartialOrd> Filter<T> for DiapasonFilter<T> {
    fn passes(&self, probe: &T) -> bool {
        *probe >= self.from && *probe <= self.to
    }
}

#[derive(doku::Document, Serialize, Deserialize, Clone, Debug, PartialEq, Hash)]
pub enum PartialEqFilter<T: PartialEq> {
    Diapason(DiapasonFilter<T>),
    Eq(EqFilter<T>)
}

impl<T: PartialEq + PartialOrd> Filter<T> for PartialEqFilter<T> {
    fn passes(&self, probe: &T) -> bool {
        match self {
            PartialEqFilter::Diapason(f) => { f.passes(&probe) }
            PartialEqFilter::Eq(f) => { f.passes(&probe) }
        }
    }
}

#[derive(doku::Document, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ParticleFilter {
    Energy(DiapasonFilter<f64>),
    MomentumEnergy(DiapasonFilter<f64>),
    MassEnergy(DiapasonFilter<f64>),
    ZAxisAngle(DiapasonFilter<f64>),
    ElectricCharge(PartialEqFilter<f64>),
    BaryonCharge(PartialEqFilter<f64>),
    LeptonCharge(PartialEqFilter<f64>),
    Code(EqFilter<i32>),
    Name(EqFilter<String>),
}
impl Eq for ParticleFilter {}

impl<T: Particle> Filter<(&T, &T::Decoder)> for ParticleFilter {
    fn passes(&self, (probe, dec): &(&T, &T::Decoder)) -> bool {
        match self {
            ParticleFilter::Energy(f) => { f.passes(&probe.energy(dec)) },
            ParticleFilter::MomentumEnergy(f) => { f.passes(&probe.momentum_energy(dec)) },
            ParticleFilter::MassEnergy(f) => { f.passes(&probe.mass_energy(dec)) },
            ParticleFilter::ZAxisAngle(f) => { f.passes(&probe.z_angle(dec)) },
            ParticleFilter::ElectricCharge(f) => { f.passes(&probe.e_charge(dec)) },
            ParticleFilter::BaryonCharge(f) => { f.passes(&probe.b_charge(dec)) },
            ParticleFilter::LeptonCharge(f) => { f.passes(&probe.l_charge(dec)) },
            ParticleFilter::Code(f) => { f.passes(&probe.code(dec)) },
            ParticleFilter::Name(f) => { f.passes(&probe.name(dec)) },
        }
    }
}

pub trait Particle {

    type Decoder;

    fn momentum_energy(&self, dec: &Self::Decoder) -> f64;

    fn momentum(&self, dec: &Self::Decoder) -> &(f64, f64, f64);

    fn mass_energy(&self, dec: &Self::Decoder) -> f64;

    fn energy(&self, dec: &Self::Decoder) -> f64 {
        ( self.mass_energy(dec).powi(2) + self.momentum_energy(dec).powi(2) ).sqrt()
    }

    fn z_angle(&self, dec: &Self::Decoder) -> f64 {
        let (px, py, pz) = self.momentum(dec);
        let P = self.momentum_energy(dec);
        if P > 0.0 {
            (pz / P).acos()
        } else {
            f64::NAN
        }
    }

    /// Returns Electric charge
    fn e_charge(&self, dec: &Self::Decoder) -> f64;

    /// Returns Baryon charge
    fn b_charge(&self, dec: &Self::Decoder) -> f64;

    /// Returns Lepton charge
    fn l_charge(&self, dec: &Self::Decoder) -> f64;

    fn is_final(&self, dec: &Self::Decoder) -> bool;

    fn code(&self, dec: &Self::Decoder) -> i32;

    fn name(&self, dec: &Self::Decoder) -> String ;
}

pub trait HEPEvent {
    type P: Particle;
    fn particles(&self) -> impl Iterator<Item=&Self::P> + Clone;

    fn impact_parameter(&self) -> f64;
}

pub struct HEPEventAnalyzer<'a, Event: HEPEvent> {
    events: &'a [Event],
}



#[derive(Debug, Clone, Default)]
pub struct ScalarAnalyzerResults(Vec<String>, Vec<Vec<f64>>);

impl ScalarAnalyzerResults {
    pub fn headers(&self) -> &Vec<String> {&self.0}
    pub fn values(&self) -> &Vec<Vec<f64>> {&self.1}
}

pub fn IS_FINAL_FILTER<'a, Event: HEPEvent>(x: &'a Event::P, dec: &<Event::P as Particle>::Decoder) -> bool { x.is_final(dec) }

impl<'a, Event: HEPEvent> HEPEventAnalyzer<'a, Event>
where &'a[Event]: rayon::iter::IntoParallelIterator<Item = &'a Event>
{
    pub fn new(events: &'a [Event]) -> Self { Self{events} }

    pub fn calculate_total_multiplicity(
        &self,
        event_filter: impl (Fn(&Event) -> bool) + Sync,
        filter: impl (Fn(&Event::P, &<Event::P as Particle>::Decoder) -> bool) + Sync,
        dec: &<Event::P as Particle>::Decoder
    ) -> HashMap<String, usize>
    where
        Event: Sync,
        <Event as HEPEvent>::P: 'static ,
        <Event::P as Particle>::Decoder: Sync
    {
        let mut res = HashMap::<String, usize>::new();
        res.insert("Events".to_string(), self.events.iter().filter(|e| { event_filter(*e) } ).count());
        let dec = Arc::new(dec);
        let res = self.events.par_iter().filter(|e| { event_filter(*e) } ).fold(
            || { HashMap::<String, usize>::new() },
            |mut map, event| {
                        event.particles()
                            .filter(
                                |x| filter(x, dec.as_ref())
                            )
                            .for_each(|particle| {
                                let name = particle.name(&dec);
                                if let Some(x) = map.get_mut(&name) {
                                    *x = *x+1;
                                } else {
                                    map.insert(name, 1);
                                }
                            });
                    map
            }
        ).collect::<Vec<_>>().iter().fold(
            res,
            |mut res, cur| {
                cur.iter().for_each(
                    |x| {
                        if let Some(v) = res.get_mut(x.0) {
                            *v += x.1;
                        } else {
                            res.insert(x.0.clone(), *(x.1));
                        }
                    }
                );
                res
             }
         );
        res
    }

    pub fn calculate_particle_list(
        &self,
        event_filter: impl (Fn(&Event) -> bool) + Sync,
        filter: impl (Fn(&Event::P, &<Event::P as Particle>::Decoder) -> bool) + Sync,
        criteria: Vec<ParticleListCompiler>,
        dec: &<Event::P as Particle>::Decoder
    ) -> Vec<ParticleListCompiler>
    where
        Event: Sync,
        <Event as HEPEvent>::P: 'static ,
        <Event::P as Particle>::Decoder: Sync
    {
        let dec = Arc::new(dec);
        let results = criteria.clone().par_iter().map(
            |criteria| {
                let mut criteria = criteria.clone();
                self.events.iter().filter(|e| { event_filter(*e) } ).for_each(|event| {
                    event.particles()
                        .filter(
                            |x| filter(x, dec.as_ref())
                        )
                        .for_each(|particle| {
                            if criteria.filter.iter().all(|c| c.passes(&(particle, dec.as_ref()))) {
                                criteria.data.push(ParticleListOutput::from_hep_particle::<Event>(&particle, &dec));
                            }
                        })
                });
                criteria
            }
        ).collect::<Vec<_>>();
        results
    }

    /// `criteria` - scalar criteria to calculate, calculated **after** filter
    pub fn calculate_criteria // <T: Sync + ScalarCriteria<'a, <Event::P as Particle>::Decoder, Event::P>>
    (   
            &self,
            event_filter: impl (Fn(&Event) -> bool) + Sync,
            filter: impl (Fn(&Event::P, &<Event::P as Particle>::Decoder) -> bool) + Sync,
            criteria: Vec<& (impl ScalarCriteria<'a, <Event::P as Particle>::Decoder, Event::P> +?Sized) >,//Vec<T>,
            dec: &<Event::P as Particle>::Decoder
    ) -> ScalarAnalyzerResults
    where
        <Event as HEPEvent>::P: 'static ,
        <Event::P as Particle>::Decoder: Sync
    {
        let headers = criteria.iter().map(|x| x.name() ).collect::<Vec<_>>();
        let criteria_vec = Arc::new(criteria);
        let dec = Arc::new(dec);
        let results = self.events.par_iter().filter(|e| { event_filter(*e) } ).map(
                |event| {
                    event.particles().filter(|x| {
                        filter(x, dec.as_ref())
                    }).fold(
                        criteria_vec.iter().map(|x| {(0., x)}).collect::<Vec<_>>(),
                        |mut crit, p| {
                            crit.iter_mut().for_each(
                                |x| {
                                    x.0 += x.1.get_criteria_value(&p, dec.as_ref())
                                }
                            );
                            crit
                        }
                    ).iter().map(|x| {x.0}).collect::<Vec<_>>()
                }
        ).collect::<Vec<_>>();
        ScalarAnalyzerResults(headers, results)   
    }

    pub fn calculate_distribution_criteria // <T: Sync + ScalarCriteria<'a, <Event::P as Particle>::Decoder, Event::P>>
    (   
            &self,
            event_filter: impl (Fn(&Event) -> bool) + Sync,
            filter: impl (Fn(&Event::P, &<Event::P as Particle>::Decoder) -> bool) + Sync,
            criteria: Vec<& (impl DistributionCritetia<'a, <Event::P as Particle>::Decoder, Event::P> +?Sized) >,//Vec<T>,
            dec: &<Event::P as Particle>::Decoder,
    ) -> Vec<(String, usize, Vec<(f64, f64)>, Vec<usize> )>
    where
        <Event as HEPEvent>::P: 'static ,
        <Event::P as Particle>::Decoder: Sync
    {
        let criteria_vec = Arc::new(criteria);
        let dec = Arc::new(dec);
        let results = self.events.par_iter().filter(|e| { event_filter(*e) } )
        .fold(
            || criteria_vec.iter().map(
                |c|{
                    let n=c.get_bins().len();
                    (c, 0, vec![0usize; n])
                }
            ).collect::<Vec<(_, usize, Vec::<_>)>>(),
            |mut res, event| {
                let mut part = event.particles().filter(|x| filter(x, &dec));
                // criteria calculation for event
                res.iter_mut().for_each(
                    |(crit, n, bins)| {
                        // let (r_n, vs) = crit.get_criteria_values(
                        //     part.clone(), &dec
                        // );
                        let bs = crit.get_bins().len();
                        let mut r_n = 0;
                        part.clone().map(
                            |p| {
                                crit.get_criteria_bin_index(&p, &dec)
                            }
                        ).filter(
                            |&idx| {
                                idx >= 0 && (idx as usize) < bs
                            }
                        ).for_each(
                            |idx| {
                                r_n += 1;
                                bins[idx as usize] += 1;
                            }
                        );
                        *n += r_n;
                        // bins.iter_mut().zip(vs.iter()).for_each(
                        //     |(a, b)| {
                        //         *a += b;
                        //     }
                        // );
                    }
                );
                res
            }
        ).reduce(
            || criteria_vec.iter().map(
                    |c|{
                        let n=c.get_bins().len();
                        (c, 0, vec![0usize; n])
                    }
            ).collect::<Vec::<_>>(),
            |mut target, val| {
                target.iter_mut().zip(val.iter()).for_each(
                    |(a, b)| {
                        if a.0.name() != b.0.name() {
                            panic!("Wrong distribution ananlyze behaviour! Report this error");
                        }
                        a.1 += b.1;
                        a.2.iter_mut().zip(b.2.iter()).for_each(|(x, y)| *x += y );
                    }
                );
                target
            }
        ).iter().map(
            |(a, b, c)| {
                (a.name(), b.to_owned(), a.get_bins().to_vec(), c.to_owned())
            }
        ).collect::<Vec::<_>>();
        results
    }

    /*pub fn calculate_crossections<P>(
        &self,
        crosses_configs: Vec<CrossSectionConfig>,
        event_filter: impl (Fn(&Event) -> bool) + Sync,
        filter: impl (Fn(&Event::P, &<Event::P as Particle>::Decoder) -> bool) + Sync,
        dec: &EposDict
    ) -> HashMap<String, usize>
    where
        Event: HEPEvent<P=P>,
        P: Particle<Decoder = EposDict> + 'static,
        // <Event::P as Particle>::Decoder = EposDictParticle
    {

        for cross_cfg in crosses_configs {
            let name = format!("inv-crossection-{:?}-{:?}-{:?}", cross_cfg.particles, cross_cfg.angles, cross_cfg.n);
            let h =  (cross_cfg.angles.1 - cross_cfg.angles.0) / cross_cfg.n as f64;
            let cross_vec = (0..cross_cfg.n).map(|i| { i as f64 * h + cross_cfg.angles.0}).collect::<Vec<f64>>();
            let pids = cross_cfg.particles.iter().map(
                |name| {
                    dec.get_particle_code(&name)
                }
            ).collect::<Vec<_>>();
            // let dec = Arc::new(dec.clone());
            self.events.par_iter()
                .filter(|e| { event_filter(*e) } )
                .map({
                        |event| {
                            let mut part = event.particles().filter(|x| filter(x, dec));

                        }
                    }
                );
        }
        todo!()
    }*/
}

/// Distribution criteria trait
/// use to calculate distribution of some event characteristics
/// for example, getting distribution of momentum of particles per each event
pub trait DistributionCritetia<'a, S, T>: Send + Sync//: PartialEq + Debug + Clone + Send
where T: Particle<Decoder = S> + 'static,
{
    /// get bins (HAVE TO BE SET BEFORE CALCULATING DISTRIBUTION)
    fn get_bins(&self) -> &[(f64, f64)];

    /// get for whole set of particles
    /// 
    /// returns (
    ///     .0: count of particles; 
    ///     .1: vec of len same as bins len, 
    ///         items are bin counters
    /// )
    // fn get_criteria_values(&self, ps: impl Iterator<Item=&'a T>, dec: &S) -> (usize, Vec<usize>);
    // where V: ;// Clone + Send + Sync + 'a; impl Iterator<Item=&Self::P> + Clone;
    
    /// get bin index for current particle
    /// return negative value if param of particle is less than minimum bin value
    fn get_criteria_bin_index(&self, p: &T, dec: &S) -> i64;// Clone + Send + Sync + 'a;

    fn name(&self) -> String;
}

///
pub struct ParticleCodeSelector {
    codes: HashSet<i64>
}

pub enum StandardDistributionCriteriaDefiner<Event: HEPEvent> {

    /// distribution of particle momentum angle direction
    /// angle theta - between P and Z vectors
    /// bin : -pi, pi
    /// bin value: counter
    PdirTheta,
    /// pseudorapidity distribution
    PNu,
    PNu_selected(Vec<i32>),
    PTheta_selected(Vec<i32>),
    Custom(Box::<dyn (Fn(&Event::P, &<Event::P as Particle>::Decoder) -> f64) + Sync + Send>)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StandardDistributionCriteriaDefinerBlueprint {

    /// distribution of particle momentum angle direction
    /// angle theta - between P and Z vectors
    /// bin : -pi, pi
    /// bin value: counter
    PdirTheta,
    /// pseudorapidity distribution
    PNu,
}

#[macro_export]
macro_rules! templated_std_crit_definer {
    (
        $g: ident::$i: ident $( ( $($arg:expr,)* ) )?,
        $($tmpl_in:tt)*
    ) => {
        $g::<$($tmpl_in)*>::$i $( ( $($arg,)* ) )?
    };
}

#[macro_export]
macro_rules! standard_criteria {
    (
        $Definer: ident::$DefinerVariant: ident,
        $DataFile:path,
        $DEG_MIN:expr, $DEG_MAX:expr, $DEG_CNT:expr, $NAME:expr $(, arg=$($ARG:expr,)*)?
    ) => {
        StandardDistributionCriteria::new(
            templated_std_crit_definer!(
                $Definer::$DefinerVariant $( ( $($ARG, )* ))?,
                <$DataFile as crate::fmt::generic::GenericDataContainer>::Block
            ),
            $DEG_MIN, $DEG_MAX, $DEG_CNT, $NAME
        )
    };
}

#[test]
fn test_dcrit_macro_creation() {
    /*let criteria = standard_criteria!(
        StandardDistributionCriteraDefiner::PdirTheta,
        PHQMDDataFile<'_>,
        0., 0., 0usize, "test".to_string()
    );*/
    /*let x = templated!(
        StandardDistributionCriteraDefiner::PdirTheta,
        <OSCEposDataFile<'_> as crate::fmt::generic::GenericDataContainer>::Block
    );*/
}


pub struct StandardDistributionCriteria<Event: HEPEvent> {
    definer: StandardDistributionCriteriaDefiner<Event>,
    min: f64,
    max: f64,
    dx: f64,
    bins: Vec<(f64, f64)>,
    name: String,
}

impl<Event: HEPEvent> StandardDistributionCriteria<Event> {
    pub fn new(definer: StandardDistributionCriteriaDefiner<Event>,
               min: f64, max: f64, bin_cnt: usize, name: String
    ) -> Self {
        let dx: f64 = (max - min) / (bin_cnt as f64);
        Self {
            definer,
            min,
            max,
            dx,
            bins: {
                (0..bin_cnt).map(
                    |i| {
                        let i = i as f64;
                        (min+dx*i, min+dx*(i+1.))
                    }
                ).collect()
            },
            name
        }
    }
}

#[test]
pub fn cuttest() {
    let s = StandardDistributionCriteria::new(StandardDistributionCriteriaDefiner::PNu::<OSCEposBlock>, 0., PI+0.1, 2, "123".to_string());
    println!("{:?}", s.get_bins());
}

impl<'a, S, Event: HEPEvent> DistributionCritetia<'a, S, Event::P> for StandardDistributionCriteria<Event>
    where Event::P: Particle<Decoder = S> + 'static,
{
    fn get_bins(&self) -> &[(f64, f64)] {
        &self.bins
    }
   
    fn get_criteria_bin_index(&self, p: &Event::P, dec: &S) -> i64 {
        let value = match &self.definer {
            StandardDistributionCriteriaDefiner::PdirTheta => {
                let (x, y, z) = p.momentum(dec);
                ( (z) / ((x*x+y*y+z*z).sqrt()) ).acos()
            },
            StandardDistributionCriteriaDefiner::PNu => {
                pseudorapidity(p.momentum(dec))
            },
            StandardDistributionCriteriaDefiner::PNu_selected(v) => {
                if v.contains(&p.code(dec)) {
                    pseudorapidity(p.momentum(dec))
                } else {
                    self.max + self.dx + self.dx
                }
            }
            StandardDistributionCriteriaDefiner::Custom(cst) => {
                cst.as_ref()(p, dec)
            },
            StandardDistributionCriteriaDefiner::PTheta_selected(v) => {
                if v.contains(&p.code(dec)) {
                    let (x, y, z) = p.momentum(dec);
                    ( (z) / ((x*x+y*y+z*z).sqrt()) ).acos()
                } else {
                    // println!("[WARNING] {:?} out of context", p);
                    self.max + self.dx + self.dx
                }
            }
        };
        // println!(">>>{} :: {}", value, ((value-self.min) / self.dx).ceil() as i64);
        ((value-self.min) / self.dx).ceil() as i64
    }

    fn name(&self) -> String {
        self.name.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticleListOutput {
    pub id: i32,
    pub mass: f64,
    pub q_charge: f64,
    pub p_z: f64,
    pub p_t: f64,
    pub E: f64,
    pub beta: f64,
    pub gamma: f64,
    pub y: f64,
    pub angle: f64,

}

impl ParticleListOutput {
    pub fn from_hep_particle<Event: HEPEvent>(value: &Event::P, d: &<Event::P as Particle>::Decoder) -> Self
    {
        let (px, py, pz) = *value.momentum(d);
        let pt = (px.powi(2) + py.powi(2)).sqrt();
        Self {
            id: value.code(d),
            mass: value.mass_energy(d),
            q_charge: value.e_charge(d),
            p_z: pz,
            p_t: pt,
            E: value.energy(d),
            beta: beta(value, d),
            gamma: gamma(value, d),
            y: rapidity(value, d),
            angle: value.z_angle(d) // (pz / value.momentum_energy(d)).acos(),
        }
    }

    pub fn head() -> String {
        format!(
            "{};{};{};{};{};{};{};{};{};{};",
            "id",
            "mass",
            "q_charge",
            "p_z",
            "p_t",
            "E",
            "beta",
            "gamma",
            "y",
            "angle"
        )
    }

    pub fn as_csv(&self) -> String {
        format!(
            "{};{};{};{};{};{};{};{};{};{};",
            self.id,
            self.mass,
            self.q_charge,
            self.p_z,
            self.p_t,
            self.E,
            self.beta,
            self.gamma,
            self.y,
            self.angle
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticleListCompiler {
    //pub id_filter: HashSet<i32>,
    pub filter: Vec<ParticleFilter>,
    pub data: Vec<ParticleListOutput>,
}

impl ParticleListCompiler {

    pub fn new(filter: Vec<ParticleFilter>) -> Self {
        Self {
            filter,
            data: Vec::new(),
        }
    }
    pub fn clean_clone(&self) -> Self {
        Self {
            filter: self.filter.clone(),
            data: vec![]
        }
    }
}