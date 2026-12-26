//! Services of a station: market, fuel, repairs, outfitting, shipyard.

use crate::arms::{Arm, Armor, Vehicle};
use crate::economy::{self, good_index, Market, GOODS};
use crate::fit::{self, design, slots, Fit, Module};
use crate::galaxy::{Body, Kind, Port};
use crate::game::{Event, Game, Mode, Target};
use crate::kinds::{Faction, Grade, Hull, Tech};
use crate::rng::{derive, Rng};
use crate::ship::{Ship, Team};

/// Used parts and used ships bring less than new ones.
const USED: f64 = 0.8;
/// Numbers from here on in the list of markets mean carriers instead of bodies.
pub const CARRIED: usize = 1000;
/// Stock of ship and module dealers changes this often, in seconds of play.
const SEASON: f64 = 3600.0;

impl Game {
    pub fn dock_station(&self) -> Option<&Body> {
        if let Mode::Docked(i) = self.mode { self.sys.bodies.get(i) } else { None }
    }
    /// The market of a station in this system, as the pilot finds it now.
    pub fn market(&self, i: usize) -> Option<Market> {
        let b = self.sys.bodies.get(i)?;
        let mut m = match self.life.markets.get(&self.stand(i)) {
            Some(m) => m.clone(),
            None => Market::new(self.galaxy.profile_of(self.here, b)?, self.time),
        };
        m.favour = self.life.standing.price(b.faction);
        m.permit = self.life.standing.permits(b.faction, economy::Legal::Restricted);
        m.advance(self.time);
        Some(m)
    }
    /// Under which numbers the market of a station is remembered. A carrier takes its market along.
    pub fn stand(&self, i: usize) -> (usize, usize) {
        self.galaxy.carrier(&self.sys.bodies[i]).map_or((self.here, i), |n| (0, CARRIED + n))
    }
    /// Units that still fit into the hold.
    pub fn fits(&self, good: usize) -> u32 {
        self.room() / GOODS[good].bulk.max(1)
    }
    pub fn buy(&mut self, good: usize, n: u32) -> u32 {
        let Mode::Docked(i) = self.mode else { return 0 };
        let Some(mut m) = self.market(i) else { return 0 };
        let deal = m.buy(good, n.min(self.fits(good)), self.credits);
        self.credits -= deal.credits;
        self.cargo[good] += deal.units;
        self.life.markets.insert(self.stand(i), m);
        deal.units
    }
    pub fn sell(&mut self, good: usize, n: u32) -> u32 {
        let Mode::Docked(i) = self.mode else { return 0 };
        let Some(mut m) = self.market(i) else { return 0 };
        let deal = m.sell(good, n.min(self.cargo[good]));
        let pay = (deal.credits as f64 * (1.0 + self.life.bonus().trade as f64)).round() as i64;
        self.credits += pay;
        self.cargo[good] -= deal.units;
        self.life.markets.insert(self.stand(i), m);
        deal.units
    }
    /// Puts goods into the hold, as far as they fit. Below zero they are taken out.
    pub fn stow(&mut self, key: &str, n: i32) -> i32 {
        let Some(i) = good_index(key) else { return 0 };
        let n = if n > 0 { (n as u32).min(self.fits(i)) as i32 } else { -(self.cargo[i].min(n.unsigned_abs()) as i32) };
        self.cargo[i] = (self.cargo[i] as i32 + n).max(0) as u32;
        n
    }

    fn fuel_price(&self) -> f64 {
        // Large tanks are filled with raw hydrogen at a bulk price
        let bulk = 1.0 / (1.0 + self.me().spec().fuel as f64 / 60.0).powf(0.6);
        if let Mode::Docked(i) = self.mode { self.market(i).map_or(110.0, |m| m.fuel_price()) * bulk } else { 110.0 }
    }
    pub fn refuel_cost(&self) -> i64 {
        ((self.me().spec().fuel - self.fuel).max(0.0) as f64 * self.fuel_price()).ceil() as i64
    }
    pub fn refuel(&mut self) {
        let (full, price) = (self.me().spec().fuel, self.fuel_price());
        let t = ((full - self.fuel) as f64).min(self.credits as f64 / price).max(0.0);
        self.credits = (self.credits - (t * price).ceil() as i64).max(0);
        self.fuel = (self.fuel + t as f32).min(full);
    }
    pub fn repair_cost(&self) -> i64 {
        let s = self.me();
        let damage = (1.0 - s.hull / s.spec().hull).clamp(0.0, 1.0);
        // Rooms cost less than plates, but nothing is free
        let rooms = self.wounds.iter().map(|w| w.wear + w.breach + w.fire).sum::<f32>() / self.wounds.len().max(1) as f32;
        let damage = (damage + rooms * 0.25).min(1.0);
        if damage < 0.002 { 0 } else { economy::repair_cost(s.class(), s.fit.grade(), damage) }
    }
    pub fn repair(&mut self) -> bool {
        let c = self.repair_cost();
        let ok = c <= self.credits;
        if ok {
            self.credits -= c;
            self.ships[0].hull = self.me().spec().hull;
            self.wounds.clear();
        }
        ok
    }
    pub fn pay_bounty(&mut self) -> bool {
        let ok = self.bounty <= self.credits;
        if ok {
            self.credits -= self.bounty;
            self.bounty = 0;
        }
        ok
    }

    // --- Dealers ---

    /// 0 for a lonely outpost, 3 for a great shipyard of high technology.
    fn level(&self, b: &Body) -> usize {
        let Kind::Station(trade, port) = b.kind else { return 0 };
        use economy::Trade::*;
        (match port { Port::Outpost => 0, Port::Refinery => 1, Port::Titan => 3, _ => 2 } + usize::from(matches!(trade, Technology | Military | Industry | Research))).min(3)
    }
    fn season(&self) -> u64 {
        (self.time / SEASON) as u64
    }
    pub fn modules_for_sale(&self) -> Vec<Module> {
        self.dock_station().map_or(vec![], |b| fit::offers(b.seed, self.season(), self.level(b)))
    }
    /// Complete ships on display: small ones everywhere, giants only at great yards.
    pub fn ships_for_sale(&self) -> Vec<Fit> {
        let Some(b) = self.dock_station() else { return vec![] };
        let level = self.level(b);
        let mut r = Rng(derive(derive(b.seed, 0x5419), self.season()));
        let top = [3, 5, 7, 10][level];
        Hull::ALL.into_iter().take(top).filter_map(|h| {
            // The first four classes are always there, larger ones come and go
            let (there, grade, tech) = (r.chance(if (h as usize) < 4 { 1.0 } else { 0.72 }), r.below(2 + level), r.below(1 + level.min(2)));
            there.then(|| Fit::stock(h, b.faction, Grade::ALL[grade.min(5)], Tech::ALL[tech.min(2)]))
        }).collect()
    }
    /// What the dealer gives for the ship of the player.
    pub fn trade_in(&self) -> i64 {
        let s = self.me();
        (s.fit.price() as f64 * USED * (0.5 + 0.5 * (s.hull / s.spec().hull) as f64)) as i64
    }
    pub fn buy_ship(&mut self, fit: Fit) -> Result<(), &'static str> {
        let cost = fit.price() - self.trade_in();
        if cost > self.credits {
            return Err("Not enough credits");
        }
        let me = self.me();
        let new = Ship::new(me.id, fit, Team::Player, me.pos, me.angle);
        if self.cargo_used() > new.spec().cargo {
            return Err("Your cargo does not fit its hold");
        }
        self.credits -= cost;
        self.ships[0] = new;
        self.wounds.clear();
        self.fuel = self.me().spec().fuel;
        // Spare parts of another ship class are sold with the old ship
        let spare = std::mem::take(&mut self.life.spares);
        let hull = self.me().class();
        self.credits += spare.iter().map(|m| (m.price(hull) as f64 * USED * 0.5) as i64).sum::<i64>().min(cost.max(0));
        self.changed();
        Ok(())
    }

    // --- Armoury ---

    pub fn buy_arm(&mut self, a: Arm) -> Result<(), &'static str> {
        if self.kit.arms.contains(&a) {
            return Err("You already carry one");
        }
        self.pay(a.price())?;
        self.kit.arms.push(a);
        self.kit.arms.sort();
        self.kit.hand = self.kit.arms.iter().position(|x| *x == a).unwrap_or(0);
        Ok(())
    }
    /// Buys armour, or puts on what is already owned.
    pub fn wear(&mut self, a: Armor) -> Result<(), &'static str> {
        if !self.kit.armors.contains(&a) {
            self.pay(a.price())?;
            self.kit.armors.push(a);
        }
        self.kit.armor = a;
        self.events.push(Event::Save);
        Ok(())
    }
    /// Buys a vehicle, or takes one that is already owned along.
    pub fn drive_with(&mut self, v: Vehicle) -> Result<(), &'static str> {
        if !self.kit.vehicles.contains(&v) {
            self.pay(v.price())?;
            self.kit.vehicles.push(v);
        }
        self.kit.ride = v;
        self.events.push(Event::Save);
        Ok(())
    }
    fn pay(&mut self, n: i64) -> Result<(), &'static str> {
        if n > self.credits {
            return Err("Not enough credits");
        }
        self.credits -= n;
        self.events.push(Event::Save);
        Ok(())
    }

    // --- Outfitting ---

    pub fn module_value(&self, m: Module) -> i64 {
        (m.price(self.me().class()) as f64 * USED) as i64
    }
    /// Buys a module and installs it. The old one goes to the dealer.
    pub fn install(&mut self, slot: usize, m: Module) -> Result<(), &'static str> {
        let price = m.price(self.me().class());
        let old = self.me().fit.slots.get(slot).copied().flatten().map_or(0, |o| self.module_value(o));
        if price - old > self.credits {
            return Err("Not enough credits");
        }
        self.swap(slot, Some(m))?;
        self.credits -= price - old;
        Ok(())
    }
    /// Installs a spare part; the old module becomes a spare part.
    pub fn install_spare(&mut self, slot: usize, spare: usize) -> Result<(), &'static str> {
        let m = *self.life.spares.get(spare).ok_or("No such part")?;
        let old = self.me().fit.slots.get(slot).copied().flatten();
        self.swap(slot, Some(m))?;
        self.life.spares.remove(spare);
        self.life.spares.extend(old);
        Ok(())
    }
    pub fn sell_module(&mut self, slot: usize) -> Result<(), &'static str> {
        let m = self.me().fit.slots.get(slot).copied().flatten().ok_or("The slot is empty")?;
        self.swap(slot, None)?;
        self.credits += self.module_value(m);
        Ok(())
    }
    /// Changes one slot, unless the cargo would no longer fit.
    fn swap(&mut self, slot: usize, m: Option<Module>) -> Result<(), &'static str> {
        let mut fit = self.me().fit.clone();
        let kind = slots(fit.hull).nth(slot).ok_or("No such slot")?;
        if m.is_some_and(|m| !kind.takes(m.kind)) {
            return Err("This module does not fit here");
        }
        fit.slots[slot] = m;
        let s = fit.spec();
        if self.cargo_used() > s.cargo {
            return Err("Empty the hold first");
        }
        if self.life.reserved().1 > s.bunks as u32 {
            return Err("Passengers live there");
        }
        self.ships[0].refit(fit);
        self.fuel = self.fuel.min(self.me().spec().fuel);
        self.changed();
        Ok(())
    }
    /// After any change of the ship: jump range and crew quarters may differ.
    fn changed(&mut self) {
        if let Some(c) = self.course {
            self.plot(c);
        }
        self.tune();
        self.events.push(Event::Save);
    }
    pub fn hull_value(&self) -> i64 {
        design(self.me().class()).price
    }

    /// The best single load from this station to another one in this system: good, units, profit and where to.
    pub fn best_run(&self) -> Option<(usize, u32, i64, usize)> {
        let Mode::Docked(here) = self.mode else { return None };
        let from = self.market(here)?;
        let hold = self.room().max(1);
        (0..self.sys.bodies.len()).filter(|i| *i != here && self.sys.bodies[*i].is_port()).filter_map(|i| {
            let to = self.market(i)?;
            let pair = [&from, &to];
            economy::best_routes(&pair, hold, self.credits).into_iter().find(|r| r.from == 0).map(|r| (r.good, r.units, r.profit, i))
        }).max_by_key(|r| r.2)
    }
    pub fn aim_for(&mut self, body: usize) {
        self.target = Some(Target::Body(body));
    }
    /// Whether the station lets the pilot in at all.
    pub fn welcome(&self, f: Faction) -> bool {
        self.life.standing.docks(f)
    }
}
