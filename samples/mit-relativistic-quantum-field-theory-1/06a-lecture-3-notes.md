<!-- pdf2md:added -->
[← Lecture 2 Notes](05a-lecture-2-notes.md) · [Contents](00-contents.md) · [Lecture 3: transcript](06-lecture-3-why-quantum-field-theory.md) · [Lecture 4 Notes →](07a-lecture-4-notes.md)

---

# Lecture 3 Notes

<sup>Lecture 3 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=-P2opzekpX8), the text between them is rewritten from the [transcript](06-lecture-3-why-quantum-field-theory.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-3-feb-13-2023"></a>Lecture 3 (Feb. 13, 2023)

_Why quantum field theory: the inadequacy of relativistic quantum mechanics, field theory as a continuum description of discrete systems, the plan for the semester, quantization of the harmonic oscillator in the Heisenberg picture, canonical quantization of the free scalar field._

<a id="s-3-1"></a>

## 3.1 Recap: One Equation, Two Interpretations

<sup>[▶ 0:10](https://www.youtube.com/watch?v=-P2opzekpX8&t=10s)</sup>

Last lecture we discussed Noether's theorem: for every continuous symmetry there is a conserved current. We also started to ask how to unify special relativity and quantum mechanics. The most immediate idea is what is called relativistic quantum mechanics: a generalization of the Schrödinger equation. The non-relativistic relation between energy and momentum leads to the non-relativistic Schrödinger equation,

<a id="eq-3.1"></a>

```math
E = \frac{p^{2}}{2 m} \quad \Longrightarrow \quad \text{non-relativistic Schrödinger equation} , \qquad \text{(3.1)}
```

and in the same way the relation for a relativistic particle leads to the Klein-Gordon equation,

<a id="eq-3.2"></a>

```math
E^{2} = \vec{p}^{\, 2} + m^{2} \quad \Longrightarrow \quad \partial^{2} \psi - m^{2} \psi = 0 . \qquad \text{(3.2)}
```

As a generalization of the Schrödinger equation, this is meant to describe the quantum mechanics of a free relativistic particle of mass $`m`$: here $`\psi ( t , \vec{x} )`$ is the wave function of a relativistic particle of mass $`m`$.

We also noticed that this equation is the same as the simplest field theory equation. The simplest scalar field theory, the simplest relativistically invariant theory one can write down, has the action

<a id="eq-3.3"></a>

```math
S = - \frac{1}{2} \int d^{4}x \left( \partial_{\mu} \phi \, \partial^{\mu} \phi + m^{2} \phi^{2} \right) , \qquad \text{(3.3)}
```

and its equation of motion is

<a id="eq-3.4"></a>

```math
\partial^{2} \phi - m^{2} \phi = 0 . \qquad \text{(3.4)}
```

This has exactly the same form as [(3.2)](#eq-3.2), but a completely different physical interpretation: $`\phi ( t , \vec{x} )`$ is a **classical field**.

Not only are the interpretations of $`\psi`$ and $`\phi`$ different; the interpretation of $`\vec{x}`$ is different too. In [(3.4)](#eq-3.4), $`\vec{x}`$ is just a label: it labels the location in space at which the field is defined. In [(3.2)](#eq-3.2), $`\vec{x}`$ is the eigenvalue of the position operator of the relativistic particle.

<a id="s-3-2"></a>

## 3.2 Difficulties of Relativistic Quantum Mechanics

<sup>[▶ 4:58](https://www.youtube.com/watch?v=-P2opzekpX8&t=298s)</sup>

The interpretation of [(3.2)](#eq-3.2) as the equation for a wave function has a number of difficulties.

**(i) There is no sensible way to define a positive definite probability density**, as you will show in [problem set 2](41-problem-set-2.md). If the equation is to be read as a wave equation for a wave function, there must be a probability density, because in quantum mechanics probability should be conserved.

**(ii) There are negative energy states.** They come from the square: taking the square root of $`E^{2}`$ gives a minus sign as well as a plus sign. Classically one can throw the negative energies away by hand; in quantum mechanics they cannot be avoided.

**(iii) The equation describes a fixed number of particles.** The particle number cannot change. Equation [(3.2)](#eq-3.2) describes a single particle. To describe two particles, one has to write down a separate equation for a different wave function,

<a id="eq-3.5"></a>

```math
\psi ( \vec{x}_{1} , \vec{x}_{2} , t ) , \qquad \text{(3.5)}
```

and so on. But this does not make sense in a relativistic system. Since $`E = m c^{2}`$, whenever there is enough energy it should be possible to create particles, so the number of particles in a given process is not conserved. A formalism in which the number of particles is fixed and cannot change cannot describe such a process. This is the most fundamental difficulty.

**(iv) There is a fundamental asymmetry between $`t`$ and $`\vec{x}`$.** In the wave equation, $`t`$ is just a parameter, which describes the evolution, but $`\vec{x}`$ is the eigenvalue of a quantum operator, the position operator $`\hat{\vec{x}}`$ (a hat denotes a quantum operator). The asymmetry becomes even more pronounced for two particles: [(3.5)](#eq-3.5) has two $`\vec{x}`$'s but only one $`t`$.

From (i)–(iv) we conclude that relativistic quantum mechanics, in the sense of writing down a wave equation for a wave function, **cannot be a fundamental description**. At most it is an approximate description, in situations where there is no particle creation or annihilation. When the particle number is fixed it can be used as an approximation. For example, [(3.2)](#eq-3.2) describes a particle without spin; later we will meet the analogous equation for electrons, which have spin $`\tfrac{1}{2}`$, and that equation can indeed be used to describe the electron in a hydrogen atom, as long as no new electrons are created.

**Quantum field theory addresses these difficulties.**

<sup>[▶ 10:57](https://www.youtube.com/watch?v=-P2opzekpX8&t=657s)</sup>

If we want to unify special relativity and quantum mechanics, the right formulation turns out to be quantum field theory. To describe the quantum mechanics of relativistic particles of mass $`m`$, the proper thing to do, which is a little unintuitive at first sight, is to start with the classical field theory [(3.3)](#eq-3.3), which seemingly has nothing to do with relativistic particles, and to quantize it. Once this theory is treated as a quantum field theory, it becomes a theory of an arbitrary number of relativistic particles of mass $`m`$. This is the non-intuitive part, and it is one of the miracles of field theory: it automatically gives a formalism for treating an arbitrary number of particles.

Also, in field theory both $`t`$ and $`\vec{x}`$ are parameters ($`\vec{x}`$ only labels the location). So it is easy to put them on equal ground, compatible with special relativity.

<a id="s-3-3"></a>

## 3.3 Field Theory as a Limit of Discrete Systems

<sup>[▶ 13:09](https://www.youtube.com/watch?v=-P2opzekpX8&t=789s)</sup>

As a last motivation for quantum field theory (Section 1.3 of the first chapter on the board): a field theory can also arise as the limit of a discrete system. This is the way most relevant for condensed matter physics.

Consider an example from 8.03 (vibrations and waves). A number of atoms sit on a chain, which we take to be infinite, and neighboring atoms are connected by springs. The atoms are fixed on lattice points with lattice spacing $`a`$; we label them by their positions $`x_{0} , x_{1} , x_{2} , \ldots`$, the position of the $`n`$-th atom being $`x_{n}`$. We introduce the deviation of each atom from its equilibrium position $`x_{n}^{( 0 )}`$,

<a id="eq-3.6"></a>

```math
x_{n} - x_{n}^{( 0 )} = \eta_{n} , \qquad \text{(3.6)}
```

and consider the dynamics of the $`\eta_{n}`$. The Lagrangian is the kinetic energy minus the potential energy,

<a id="eq-3.7"></a>

```math
L = T - V = \sum_{n} \left( \frac{1}{2} \mu \, \dot{\eta}_{n}^{2} - \frac{\lambda}{2} \left( \eta_{n + 1} - \eta_{n} \right)^{2} - \frac{1}{2} \sigma \, \eta_{n}^{2} \right) . \qquad \text{(3.7)}
```

The first term is the kinetic term; all atoms are assumed to have the same mass $`\mu`$. The second term is the interaction: the atoms are connected by springs, so there is a harmonic force between neighboring atoms. For the third term we imagine that there is in addition a harmonic potential that traps each atom at its own location. This is a very simple problem of springs and particles of the kind met in 8.03, where the task is to find the normal modes of the system.

Now take the limit $`a \to 0`$. If the lattice spacing is very small, and we are interested only in the behavior of the system at distances much larger than $`a`$, we do not have to resolve the individual atoms: we can treat the chain as a continuum of particles. Each $`\eta_{n} ( t )`$ is replaced by a function of the position along the chain, and the sum over $`n`$ by an integral,

<a id="eq-3.8"></a>

```math
\eta_{n} ( t ) \longrightarrow \eta ( x , t ) , \qquad a \sum_{n} \longrightarrow \int dx . \qquad \text{(3.8)}
```

Here $`x`$ labels the position, $`t`$ describes the dynamics, and $`\eta ( x , t )`$ is the deviation at the location $`x`$. The chain is treated as a one-dimensional continuum; since the lattice has spacing $`a`$, the element of length is $`a`$, and it is $`a`$ times the sum over $`n`$ that becomes $`\int dx`$.

To take the limit, we rewrite the Lagrangian slightly. We take a factor of $`a`$ out, since it is needed to turn the sum into an integral; the middle term concerns the difference of two neighbors, so there we also divide by $`a`$ inside the square and multiply by $`a`$ in front:

<a id="eq-3.9"></a>

```math
L = \sum_{n} a \left( \frac{1}{2} \frac{\mu}{a} \, \dot{\eta}_{n}^{2} - \frac{\lambda a}{2} \left( \frac{\eta_{n + 1} - \eta_{n}}{a} \right)^{2} - \frac{1}{2} \frac{\sigma}{a} \, \eta_{n}^{2} \right) . \qquad \text{(3.9)}
```

In the continuum limit the sum becomes an integral, $`\eta_{n}`$ becomes $`\eta ( x , t )`$, and the difference quotient becomes the derivative of $`\eta`$:

<a id="eq-3.10"></a>

```math
L = \int dx \left( \frac{1}{2} \tilde{\mu} \, \dot{\eta}^{2} - \frac{\tilde{\lambda}}{2} \left( \partial_{x} \eta \right)^{2} - \frac{1}{2} \tilde{\sigma} \, \eta^{2} \right) , \qquad \text{(3.10)}
```

where

<a id="eq-3.11"></a>

```math
\tilde{\mu} = \frac{\mu}{a} , \qquad \tilde{\lambda} = \lambda a , \qquad \tilde{\sigma} = \frac{\sigma}{a} . \qquad \text{(3.11)}
```

The continuum limit is taken with the quantities with a tilde held fixed. We then have a continuum Lagrangian: a classical field theory.

This theory is essentially the same as [(3.3)](#eq-3.3). Taking the factor $`\tilde{\mu}`$ out in front,

<a id="eq-3.12"></a>

```math
L = \tilde{\mu} \int dx \left( \frac{1}{2} \dot{\eta}^{2} - \frac{v^{2}}{2} \left( \partial_{x} \eta \right)^{2} - \frac{1}{2} m^{2} \eta^{2} \right) , \qquad \text{(3.12)}
```

with

<a id="eq-3.13"></a>

```math
v^{2} = \frac{\tilde{\lambda}}{\tilde{\mu}} , \qquad m^{2} = \frac{\tilde{\sigma}}{\tilde{\mu}} . \qquad \text{(3.13)}
```

For $`v = 1`$ this is, up to the overall factor, identical to [(3.3)](#eq-3.3); $`v = 1`$ corresponds to the relativistic case, with $`v`$ in the place of the speed of light. For other values of $`v`$ it is a non-relativistic field theory.

Simple as this example is, it shows a very general way of treating condensed matter systems. These often involve a lattice: in a solid, the atoms sit on a lattice. If we are interested only in the macroscopic behavior, we can treat the solid as a continuum, and if we are then interested in the quantum mechanics of such a system, quantum field theory arises naturally.

From the questions:

- There is not much to read from the condition $`v = 1`$, which relates the strength of the springs to the mass of the atoms. It only says that the relativistic limit is special: it happens at a special choice of the parameters.
- The field need not be a scalar; condensed matter systems can also be described by vector or tensor fields. One can treat phonons in this way, and also spins: for the Ising model, a lattice of spins, the average spin can be treated as a scalar field, for which one again writes down a field theory. The breakthrough in understanding what phase transitions are really about, and in describing the behavior at a phase transition, coincided with the development of field theory, and it in turn increased our understanding of quantum field theory.

<a id="s-3-4"></a>

## 3.4 Summary: All Paths Lead to QFT

<sup>[▶ 24:54](https://www.youtube.com/watch?v=-P2opzekpX8&t=1494s)</sup>

We have described three paths to quantum field theory, and they are quite general.

1. **The quantum dynamics of classical fields**, such as the electric and magnetic fields $`\vec{E}`$, $`\vec{B}`$, or the spacetime metric $`g_{\mu \nu}`$ if one is interested in gravity. Here we already have a classical field theory; but the world is quantum, and we want to understand its quantum version.

2. **It unifies special relativity and quantum mechanics.** Field theory is needed to unify them.

3. **It is the large-distance description of discrete systems.**

Together, these three cover many, many areas of physics.

<a id="s-3-5"></a>

## 3.5 Plan for the Semester

<sup>[▶ 26:40](https://www.youtube.com/watch?v=-P2opzekpX8&t=1600s)</sup>

What we have done so far is Chapter 1. (The chapters are those of the lecturer's own notes, not of a textbook.)

- **Chapter 2** discusses the simplest field theory, the action [(3.3)](#eq-3.3) with its equation of motion [(3.4)](#eq-3.4). In physics we always start with the simplest example. We will see that, when quantized, this theory describes spinless, free, massive particles. "Free" means that the particles do not interact, which is a little boring.

- **Chapter 3** describes how to treat interactions: we introduce interactions between those particles.

- **Chapter 4** goes to real physics. (The scalar field is real too: it can be used, for example, to describe the Higgs boson. But the Higgs boson is a little far from what we normally think about.) We discuss something much closer, the theory of the electron $`e^{-}`$. This is the Dirac theory; when interactions are neglected it describes free spin-$`\tfrac{1}{2}`$ particles.

- **Chapter 5** is Maxwell theory, the theory of the quantum electric and magnetic fields. Quantizing the Maxwell theory without sources (in vacuum), one finds free (again there is no interaction) massless spin-1 particles. This is what we call the photon, $`\gamma`$: the quantum of the electromagnetic field.

- **Chapter 6** combines the two: electrons, photons, and the interactions between them, $`e^{-} + \gamma + \text{interactions}`$. This is quantum electrodynamics (QED). QED is very general. It covers essentially all quantum phenomena up to the weak and the strong interactions: as long as one does not go inside the nucleus or to very high energies, it covers most of physics. That will be the end of this course.

From the questions: the gluon is also a massless spin-1 particle, but gluons interact with themselves, whereas the photon does not interact with itself. To describe gluons one has to wait for Quantum Field Theory II. So we treat essentially everything except gluons.

<a id="s-3-6"></a>

## 3.6 Quantization of the Harmonic Oscillator in the Heisenberg Picture

<sup>[▶ 33:15](https://www.youtube.com/watch?v=-P2opzekpX8&t=1995s)</sup>

We now move to Chapter 2, **free scalar field theories**: the theory [(3.3)](#eq-3.3), [(3.4)](#eq-3.4). Because it describes free particles, we call it a free scalar field theory, and we want to describe how to quantize it.

First (Section 2.1 on the board) we go quickly through the quantization of the harmonic oscillator in the Heisenberg picture, which you have already done in [problem set 1](39-problem-set-1.md). Once this example is understood in the right way, quantizing the field theory becomes trivial.

**3.6.1 The Classical Oscillator**

<sup>[▶ 34:50](https://www.youtube.com/watch?v=-P2opzekpX8&t=2090s)</sup>

For simplicity we take the mass to be $`1`$ and keep the frequency $`\omega`$:

<a id="eq-3.14"></a>

```math
L = \frac{1}{2} \dot{x}^{2} - \frac{\omega^{2}}{2} x^{2} . \qquad \text{(3.14)}
```

The conjugate momentum and the Hamiltonian are

<a id="eq-3.15"></a>

```math
p = \dot{x} , \qquad H = \frac{p^{2}}{2} + \frac{1}{2} \omega^{2} x^{2} , \qquad \text{(3.15)}
```

and the equation of motion is

<a id="eq-3.16"></a>

```math
\ddot{x} + \omega^{2} x = 0 . \qquad \text{(3.16)}
```

Look at this first as a classical theory. We know how to solve the equation: the classical solution is

<a id="eq-3.17"></a>

```math
x ( t ) = A \cos \omega t + B \sin \omega t = \frac{1}{\sqrt{2 \omega}} \left( a \, e^{- i \omega t} + a^{*} e^{i \omega t} \right) , \qquad \text{(3.17)}
```

where $`A`$ and $`B`$ are integration constants. For convenience we have also written it in complex form, with a complex constant $`a`$; this is again an integration constant, the same integration constants rewritten slightly differently. This is the complete solution of the classical problem.

**3.6.2 The Quantum Oscillator**

<sup>[▶ 37:20](https://www.youtube.com/watch?v=-P2opzekpX8&t=2240s)</sup>

When we go to the quantum theory, the classical dynamical variable becomes a quantum operator, $`x ( t ) \to \hat{x} ( t )`$; in the Heisenberg picture this operator depends on time. Equation [(3.16)](#eq-3.16) becomes an operator equation for $`\hat{x} ( t )`$, $`\partial_{t}^{2} \hat{x} + \omega^{2} \hat{x} = 0`$. It is exactly the same equation as the classical one, but with a different interpretation.

The expression [(3.17)](#eq-3.17) still solves this equation. The functions of $`t`$ in it are c-numbers; the left-hand side is now an operator; so it can only be that $`A`$ and $`B`$, and likewise $`a`$, are operators, with the complex conjugate replaced by the Hermitian conjugate:

<a id="eq-3.18"></a>

```math
\hat{x} ( t ) = \hat{A} \cos \omega t + \hat{B} \sin \omega t = \frac{1}{\sqrt{2 \omega}} \left( \hat{a} \, e^{- i \omega t} + \hat{a}^{\dagger} e^{i \omega t} \right) , \qquad a \to \hat{a} , \quad a^{*} \to \hat{a}^{\dagger} . \qquad \text{(3.18)}
```

These are the integration constants of the operator equation: $`\hat{a}`$ and $`\hat{a}^{\dagger}`$ are **constant quantum operators**. This is the quantum solution, in the form we will use most often (the form with $`\hat{A}`$ and $`\hat{B}`$ is equivalent). Taking the time derivative, one finds the momentum operator,

<a id="eq-3.19"></a>

```math
\hat{p} ( t ) = \partial_{t} \hat{x} ( t ) . \qquad \text{(3.19)}
```

With this we have already solved the quantum problem, in the sense that we have the full solution of the operator equation. What remains is to impose the canonical quantization condition. Inserting the expressions for $`\hat{x}`$ and $`\hat{p}`$ into it gives the commutator of $`\hat{a}`$ and $`\hat{a}^{\dagger}`$:

<a id="eq-3.20"></a>

```math
[ \hat{x} ( t ) , \hat{p} ( t ) ] = i \quad \Longrightarrow \quad [ \hat{a} , \hat{a}^{\dagger} ] = 1 . \qquad \text{(3.20)}
```

These are the familiar annihilation and creation operators of the harmonic oscillator.

> [!NOTE]
> **Note by Claude.** On the board the factor in front of the bracket in [(3.17)](#eq-3.17) and [(3.18)](#eq-3.18) looks like $`1 / \sqrt{2}`$ (the writing is small in the video). That is the factor for $`\omega = 1`$, which the lecturer first meant to set and then kept general. For general $`\omega`$ the factor $`1 / \sqrt{2 \omega}`$ is the one that gives [(3.20)](#eq-3.20): then $`\hat{p} ( t ) = - i \sqrt{\tfrac{\omega}{2}} \left( \hat{a} \, e^{- i \omega t} - \hat{a}^{\dagger} e^{i \omega t} \right)`$ and $`[ \hat{x} ( t ) , \hat{p} ( t ) ] = i \, [ \hat{a} , \hat{a}^{\dagger} ]`$, whereas with $`1 / \sqrt{2}`$ one would find $`[ \hat{a} , \hat{a}^{\dagger} ] = 1 / \omega`$. It is the factor of [problem set 1](39-problem-set-1.md), equation (23), and the analog of the $`1 / \sqrt{2 \omega_{\vec{k}}}`$ in [(3.26)](#eq-3.26) below. On the board $`\hat{p} ( t )`$ is not written out ("$`= \cdots`$").

Since $`\hat{x}`$ and $`\hat{p}`$ are expressed in terms of $`\hat{a}`$ and $`\hat{a}^{\dagger}`$, any operator of the theory can be expressed in terms of them: $`\hat{a}`$ and $`\hat{a}^{\dagger}`$ are the fundamental building blocks of the full quantum theory. They can therefore also be used to build the Hilbert space. The lowest state is annihilated by $`\hat{a}`$, and the higher states are obtained by acting with $`\hat{a}^{\dagger}`$ on the ground state:

<a id="eq-3.21"></a>

```math
\hat{a} | 0 \rangle = 0 , \qquad | n \rangle = \frac{1}{\sqrt{n !}} \left( \hat{a}^{\dagger} \right)^{n} | 0 \rangle . \qquad \text{(3.21)}
```

This is the full theory. With this knowledge alone, anything in the theory can be computed.

<a id="s-3-6-3"></a>

**3.6.3 Summary: The Steps of Quantization**

<sup>[▶ 43:04](https://www.youtube.com/watch?v=-P2opzekpX8&t=2584s)</sup>

All of this is very familiar, but let us summarize the steps we have used for the harmonic oscillator in a general form. The same steps can be used to quantize a field theory.

0. The classical equation of motion becomes a quantum operator equation.

1. Find the most general solution of the classical equation of motion.

2. Promote the integration constants of the classical solution in step 1 to constant quantum operators. This gives the full time evolution at the quantum level: we now know how the quantum operators evolve.

3. Impose the canonical quantization conditions. They give the commutators among the constant operators of step 2.

4. The constant operators of step 2, whose commutation relations we now know, can be used to generate the Hilbert space.

Steps 1 to 4 are very general. If they can be carried out, they apply to essentially any system: the harmonic oscillator has one degree of freedom, and one can equally treat two or three degrees of freedom, and also a field theory, with an infinite number of degrees of freedom.

From the questions:

- A finite-dimensional Hilbert space cannot be obtained by this procedure, in which we start from a classical system and quantize it. Quantum systems with a finite-dimensional Hilbert space have no classical counterpart; they are intrinsically quantum, like spin.
- The constant operators are always sufficient to generate the entire Hilbert space, for the reason seen in the oscillator: they are the integration constants of $`\hat{x}`$ and $`\hat{p}`$, so any operator of the theory can be expressed in terms of $`\hat{a}`$ and $`\hat{a}^{\dagger}`$. They are the building blocks of all operators, and one must be able to generate the Hilbert space with them.
- The vacuum state comes from the energy. Once $`\hat{x}`$ and $`\hat{p}`$ are solved for, the Hamiltonian can be written in terms of them, and one looks for the state of lowest energy. One finds that it satisfies $`\hat{a} | 0 \rangle = 0`$, and from there one finds the other states. We will use the same strategy in quantum field theory.

<a id="s-3-7"></a>

## 3.7 Quantization of the Free Scalar Field

<sup>[▶ 49:40](https://www.youtube.com/watch?v=-P2opzekpX8&t=2980s)</sup>

Now it is mechanical: we apply these steps to the theory [(3.3)](#eq-3.3). The canonical momentum density conjugate to $`\phi`$, which we called $`\pi`$ before, is the time derivative of $`\phi`$, and the Hamiltonian density can be found explicitly:

<a id="eq-3.22"></a>

```math
\pi = \dot{\phi} , \qquad \mathcal{H} = \frac{1}{2} \pi^{2} + \frac{1}{2} ( \nabla \phi )^{2} + \frac{1}{2} m^{2} \phi^{2} . \qquad \text{(3.22)}
```

The classical equation of motion is [(3.4)](#eq-3.4).

**3.7.1 The Most General Classical Solution**

<sup>[▶ 50:25](https://www.youtube.com/watch?v=-P2opzekpX8&t=3025s)</sup>

Equation [(3.4)](#eq-3.4) is easy to solve because of the translation symmetry: it can be solved by a Fourier transform. The plane waves

<a id="eq-3.23"></a>

```math
\phi ( x ) = e^{- i E t + i \vec{k} \cdot \vec{x}} \qquad \text{(3.23)}
```

provide a basis of solutions of [(3.4)](#eq-3.4). Inserting [(3.23)](#eq-3.23) into [(3.4)](#eq-3.4) gives the dispersion relation

<a id="eq-3.24"></a>

```math
E^{2} = m^{2} + \vec{k}^{2} \equiv \omega_{\vec{k}}^{2} , \qquad \omega_{\vec{k}} \equiv \sqrt{\vec{k}^{2} + m^{2}} . \qquad \text{(3.24)}
```

> [!NOTE]
> **Note by Claude.** In the metric of this course, $`( - , + , + , + )`$, the operator in [(3.4)](#eq-3.4) is $`\partial^{2} = \partial_{\mu} \partial^{\mu} = - \partial_{t}^{2} + \nabla^{2}`$. Acting on the plane wave [(3.23)](#eq-3.23) it gives $`E^{2} - \vec{k}^{2}`$, so [(3.4)](#eq-3.4) holds when $`E^{2} - \vec{k}^{2} - m^{2} = 0`$.

Taking the square root, $`E = \pm \omega_{\vec{k}}`$. For historical reasons one separates the two signs and defines

<a id="eq-3.25"></a>

```math
\begin{aligned} u_{\vec{k}} ( x ) &= e^{- i \omega_{\vec{k}} t + i \vec{k} \cdot \vec{x}} \qquad &&\text{("positive energy" solution)} , \\ u_{\vec{k}}^{*} ( x ) &= e^{i \omega_{\vec{k}} t - i \vec{k} \cdot \vec{x}} \qquad &&\text{("negative energy" solution)} . \end{aligned} \qquad \text{(3.25)}
```

In $`u_{\vec{k}}`$ we have inserted the positive root of $`E`$; its complex conjugate has $`- \omega_{\vec{k}}`$ in its place. The names are a little misleading (later we will see that this is not really the energy of a particle); they are just the traditional, conventional names.

Together these form a complete set of solutions of the wave equation: a complete basis is formed by $`\{ u_{\vec{k}} , u_{\vec{k}}^{*} , \text{ for all } \vec{k} \}`$. Classically, these are just plane waves, which you have also seen in 8.03.

Having a basis, we can write down the most general classical solution by putting in the integration constants and summing over all $`\vec{k}`$:

<a id="eq-3.26"></a>

```math
\phi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left( a_{\vec{k}} \, u_{\vec{k}} + a_{\vec{k}}^{*} \, u_{\vec{k}}^{*} \right) . \qquad \text{(3.26)}
```

The factor $`1 / \sqrt{2 \omega_{\vec{k}}}`$ is only for convenience; it is a convention, and one does not have to put it there. The full set of integration constants is $`\{ a_{\vec{k}} , a_{\vec{k}}^{*} , \text{ for all } \vec{k} \}`$.

**3.7.2 Promoting the Integration Constants to Operators**

<sup>[▶ 57:00](https://www.youtube.com/watch?v=-P2opzekpX8&t=3420s)</sup>

At the quantum level we just follow the rule. Having found the most general classical solution, we promote it to an operator: put hats on, and change the star to a dagger,

<a id="eq-3.27"></a>

```math
\hat{\phi} ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left( \hat{a}_{\vec{k}} \, u_{\vec{k}} + \hat{a}_{\vec{k}}^{\dagger} \, u_{\vec{k}}^{*} \right) . \qquad \text{(3.27)}
```

Now $`\{ \hat{a}_{\vec{k}} , \hat{a}_{\vec{k}}^{\dagger} , \text{ for all } \vec{k} \}`$ is the full set of constant quantum operators, and [(3.27)](#eq-3.27) solves the operator equation.

**3.7.3 Canonical Commutation Relations**

<sup>[▶ 58:10](https://www.youtube.com/watch?v=-P2opzekpX8&t=3490s)</sup>

The next step is to impose the canonical commutation relations. So far everything was straightforward; here we have to think a little. For the harmonic oscillator, or any quantum system of a single variable, there is just $`[ \hat{x} ( t ) , \hat{p} ( t ) ] = i`$. We need to come up with the generalization of this to a field theory: to the field $`\phi ( t , \vec{x} )`$ (we now write the time and the spatial coordinates separately) and its conjugate momentum density $`\pi`$. The two must be evaluated at the same time: canonical quantization conditions are always imposed at equal time. But $`\vec{x}`$ is a label of the operators, so the labels of the two need not be the same: one can be $`\vec{x}`$, the other $`\vec{x}'`$. The question is what $`[ \phi ( t , \vec{x} ) , \pi ( t , \vec{x}' ) ]`$ should be.

The answer is easy to guess. As a hint, consider a system of several particles in quantum mechanics, with dynamical variables $`\{ x_{a} , p_{a} , \; a = 1 , \ldots , n \}`$. The canonical quantization conditions are

<a id="eq-3.28"></a>

```math
[ \hat{x}_{a} ( t ) , \hat{p}_{b} ( t ) ] = i \delta_{a b} , \qquad [ \hat{x}_{a} ( t ) , \hat{x}_{b} ( t ) ] = 0 , \qquad [ \hat{p}_{a} ( t ) , \hat{p}_{b} ( t ) ] = 0 . \qquad \text{(3.28)}
```

In the field theory, $`a`$ and $`b`$ are replaced by $`\vec{x}`$ and $`\vec{x}'`$, which are just the continuum version of these labels: as we have emphasized, $`\vec{x}`$ and $`\vec{x}'`$ label the degrees of freedom, and $`\pi`$ is the analog of $`p`$. So we must have

<a id="eq-3.29"></a>

```math
\begin{aligned} [ \hat{\phi} ( t , \vec{x} ) , \hat{\phi} ( t , \vec{x}' ) ] &= 0 , \\ [ \hat{\pi} ( t , \vec{x} ) , \hat{\pi} ( t , \vec{x}' ) ] &= 0 , \\ [ \hat{\phi} ( t , \vec{x} ) , \hat{\pi} ( t , \vec{x}' ) ] &= \begin{cases} 0 & \vec{x} \neq \vec{x}' \\ \neq 0 & \vec{x} = \vec{x}' \end{cases} \end{aligned} \qquad \text{(3.29)}
```

as the generalization of [(3.28)](#eq-3.28). The last commutator should then be a Dirac delta function. But why the delta function itself, and not a derivative of it, say its hundredth derivative? That question is settled by dimensional analysis. The action [(3.3)](#eq-3.3) is dimensionless in the natural units we are using, and from that one deduces the dimension of $`\phi`$; since $`\pi = \dot{\phi}`$, the time derivative gives another factor of one over length:

<a id="eq-3.30"></a>

```math
[ \phi ] = L^{- 1} , \qquad [ \pi ] = L^{- 2} . \qquad \text{(3.30)}
```

The right-hand side of the commutator must therefore have dimension $`L^{- 3}`$, since there are no other parameters in it. That can only be the delta function, which indeed has dimension $`L^{- 3}`$, and not one of its derivatives. With the factor $`i`$, which is the convention,

<a id="eq-3.31"></a>

```math
[ \hat{\phi} ( t , \vec{x} ) , \hat{\pi} ( t , \vec{x}' ) ] = i \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(3.31)}
```

From the questions:

- Here $`\vec{x}`$ is never an operator. It is always just the label of the spatial location, the label of the field theory.
- That the classical equation of motion translates directly into the operator equation is an extension of the usual procedure of quantum mechanics. Already for a system of a single variable, such as the harmonic oscillator, there is this correspondence: when a classical system is quantized, its classical equation of motion becomes a quantum operator equation. Quantum field theory is just the quantum theory of an infinite number of degrees of freedom. We are not changing the rules of quantum mechanics, so we again promote the classical equation to an operator equation.
- The procedure always ends with operators that are constant in time, because a second-order differential equation always has integration constants.
- As in quantum mechanics, the commutators can be understood from the Poisson brackets of the classical theory. One first generalizes the standard Poisson bracket for a finite number of degrees of freedom to the classical field variables; quantum mechanically these brackets become commutators. This is another route to the commutation relations [(3.29)](#eq-3.29), [(3.31)](#eq-3.31).

**3.7.4 The Commutation Relations of the Oscillators**

<sup>[▶ 1:08:10](https://www.youtube.com/watch?v=-P2opzekpX8&t=4090s)</sup>

We have the expression [(3.27)](#eq-3.27) for $`\hat{\phi}`$; taking its time derivative gives the expression for $`\hat{\pi}`$. Inserting both into [(3.29)](#eq-3.29) and [(3.31)](#eq-3.31), one finds the commutation relations among the $`a_{\vec{k}}`$. This is a slightly tedious calculation, though a little bit fun, and it is left to you ([problem set 2](41-problem-set-2.md)). From now on we suppress the hats, since writing them over and over is too tiring. The result is

<a id="eq-3.32"></a>

```math
\begin{aligned} [ a_{\vec{k}} , a_{\vec{k}'} ] &= [ a_{\vec{k}}^{\dagger} , a_{\vec{k}'}^{\dagger} ] = 0 , \\ [ a_{\vec{k}} , a_{\vec{k}'}^{\dagger} ] &= ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \end{aligned} \qquad \text{(3.32)}
```

with a three-dimensional delta function in $`\vec{k}`$. Again this is a straightforward generalization of what one finds for several harmonic oscillators, where the $`a`$'s of different oscillators commute. From these commutation relations we conclude:

**After quantization, the theory becomes an infinite number of decoupled harmonic oscillators, labeled by the continuous parameters $`\vec{k}`$**, the wave number. For each $`\vec{k}`$ there are $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$; the $`a`$'s commute among themselves, the $`a^{\dagger}`$'s commute among themselves, but $`a`$ and $`a^{\dagger}`$ do not commute. The last line of [(3.32)](#eq-3.32) is the continuum generalization of $`[ a , a^{\dagger} ] = 1`$, a delta function taking the place of the $`1`$ because the label is a continuous variable.

From the questions: about the commutators at different times one cannot say for sure in this way. One might expect Lorentz invariance to put $`t`$ and $`\vec{x}`$ on the same footing here too. It does not: the quantization condition belongs to quantum mechanics, and in quantum mechanics $`t`$ and $`\vec{x}`$ are not on the same footing. One can require the action to treat them alike, but once one starts to quantize the theory, $`t`$ has a pronounced role. The canonical commutation relations cannot be written in terms of the four-vector $`x`$; they have to be imposed at equal time.

**3.7.5 Outlook**

<sup>[▶ 1:12:55](https://www.youtube.com/watch?v=-P2opzekpX8&t=4375s)</sup>

From here on it is easy: we can build up the Hilbert space, since we just have an infinite number of harmonic oscillators. That we get harmonic oscillators is no surprise. As we saw in [Section 3.3](#s-3-3), this field theory can be written as the continuum limit of particles on a chain, and in that 8.03 example, once the normal modes are found, the system is just a bunch of harmonic oscillators. Here we have the three-dimensional version of that.

Next time we will see that each excitation of these harmonic oscillators can be interpreted as a spacetime particle; that is the cool thing about it. We define the vacuum and act with the creation operators on it, and we will find that each excitation corresponds to a relativistic particle. This is how the theory can contain an arbitrary number of particles: an oscillator can be excited as many times as one wants, and each excitation is a particle.

---

[← Lecture 2 Notes](05a-lecture-2-notes.md) · [Contents](00-contents.md) · [Lecture 3: transcript](06-lecture-3-why-quantum-field-theory.md) · [Lecture 4 Notes →](07a-lecture-4-notes.md)
