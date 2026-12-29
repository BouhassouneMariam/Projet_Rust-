use crate::appels::PileAppels;
use crate::{decoder, memoire, operations, sauts, Instruction, Pile};
use contrats::{
    Action, Bilan, Budget, Environnement, Faute, Lecture, Memoire, Moteur, Programme, Tentative,
};

pub struct Vm;

enum Arret<E> {
    Machine(Faute),
    Environnement(E),
}

impl<E> From<Faute> for Arret<E> {
    fn from(faute: Faute) -> Self {
        Self::Machine(faute)
    }
}

struct Tour {
    pc: usize,
    pile: Pile,
    appels: PileAppels,
    restant: u16,
    bilan: Bilan,
}

impl Moteur for Vm {
    fn executer<E: Environnement>(
        &mut self,
        programme: &Programme,
        memoire: Memoire,
        budget: Budget,
        environnement: &mut E,
    ) -> Result<Bilan, E::Erreur> {
        let mut tour = Tour {
            pc: 0,
            pile: Pile::default(),
            appels: PileAppels::default(),
            restant: budget.get(),
            bilan: Bilan {
                mem: memoire,
                gas_used: 0,
                fault: None,
                act: None,
                trace: Vec::with_capacity(usize::from(budget.get())),
            },
        };

        match tour.derouler(programme, environnement) {
            Ok(()) => {}
            Err(Arret::Machine(faute)) => tour.bilan.fault = Some(faute),
            Err(Arret::Environnement(erreur)) => return Err(erreur),
        }
        tour.bilan.gas_used = budget.get() - tour.restant;
        Ok(tour.bilan)
    }
}

impl Tour {
    fn lire(&mut self, code: &[u8]) -> Result<Instruction, Faute> {
        let instruction = decoder(code, self.pc)?;
        self.restant = self
            .restant
            .checked_sub(instruction.cout_gaz())
            .ok_or(Faute::OutOfGas)?;
        self.pc += instruction.taille();
        Ok(instruction)
    }

    fn agir<E: Environnement>(
        &mut self,
        numero: u8,
        environnement: &mut E,
    ) -> Result<(), Arret<E::Erreur>> {
        if self.bilan.act.is_some() {
            return Err(Faute::AlreadyActed.into());
        }
        let kind = match numero {
            0 => Action::Move,
            1 => Action::Take,
            2 => Action::Drop,
            3 => Action::Eat,
            _ => return Err(Faute::BadAction.into()),
        };
        let arg = self.pile.depiler()?;
        let ok = environnement.act(kind, arg).map_err(Arret::Environnement)?;
        self.bilan.act = Some(Tentative { kind, arg, ok });
        self.pile.empiler(i64::from(ok))?;
        Ok(())
    }

    fn derouler<E: Environnement>(
        &mut self,
        programme: &Programme,
        environnement: &mut E,
    ) -> Result<(), Arret<E::Erreur>> {
        use Instruction::*;

        loop {
            let instruction = self.lire(&programme.code)?;
            let pile = &mut self.pile;
            match instruction {
                Halt => return Ok(()),
                Const(k) => pile.empiler_constante(&programme.constantes, k)?,
                PushI16(n) => pile.empiler(i64::from(n))?,
                Drop => {
                    pile.depiler()?;
                }
                Dup => pile.dupliquer()?,
                Swap => pile.echanger()?,
                Over => pile.copier_avant_dernier()?,
                Rot => pile.tourner()?,
                ConstX => pile.remplacer_indice_par_constante(&programme.constantes)?,

                Add => operations::add(pile)?,
                Sub => operations::sub(pile)?,
                Mul => operations::mul(pile)?,
                Div => operations::div(pile)?,
                Mod => operations::modulo(pile)?,
                Neg => operations::neg(pile)?,
                Eq => operations::eq(pile)?,
                Lt => operations::lt(pile)?,
                Gt => operations::gt(pile)?,
                Not => operations::not(pile)?,
                And => operations::and(pile)?,
                Or => operations::or(pile)?,
                Xor => operations::xor(pile)?,
                Shl => operations::shl(pile)?,
                Shr => operations::shr(pile)?,
                BNot => operations::bnot(pile)?,
                Sar => operations::sar(pile)?,

                LoadX => memoire::loadx(pile, &self.bilan.mem)?,
                StoreX => memoire::storex(pile, &mut self.bilan.mem)?,
                Load(k) => memoire::load(pile, &self.bilan.mem, k)?,
                Store(k) => memoire::store(pile, &mut self.bilan.mem, k)?,

                Jmp(d) => self.pc = sauts::relatif(&programme.code, self.pc, d)?,
                Jz(d) | Jnz(d) => {
                    let est_zero = pile.depiler()? == 0;
                    if est_zero == matches!(instruction, Jz(_)) {
                        self.pc = sauts::relatif(&programme.code, self.pc, d)?;
                    }
                }
                JumpDest => {}
                JmpX => self.pc = sauts::absolu(&programme.code, pile.depiler()?)?,

                Call(d) => {
                    self.appels.empiler(self.pc)?;
                    self.pc = sauts::relatif(&programme.code, self.pc, d)?;
                }
                CallX => {
                    let cible = pile.depiler()?;
                    self.appels.empiler(self.pc)?;
                    self.pc = sauts::absolu(&programme.code, cible)?;
                }
                Return => self.pc = self.appels.depiler()?,

                Sense(k) => match environnement.sense(k).map_err(Arret::Environnement)? {
                    Lecture::Valeur(v) => pile.empiler(v)?,
                    Lecture::Faute(faute) => return Err(faute.into()),
                },
                Act(k) => self.agir(k, environnement)?,
                Rand => pile.empiler(environnement.rand().map_err(Arret::Environnement)?)?,
                Gas => pile.empiler(i64::from(self.restant))?,
                Trace => self.bilan.trace.push(pile.depiler()?),
            }
        }
    }
}
