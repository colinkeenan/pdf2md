<!-- pdf2md:added -->
[← Lecture 15 Notes](18a-lecture-15-notes.md) · [Contents](00-contents.md) · [Lecture 16: transcript](19-lecture-16-quantization-of-the-dirac-theory.md) · [Lecture 17 Notes →](20a-lecture-17-notes.md)

---

# Lecture 16 Notes

<sup>Lecture 16 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=2tq6-8OGNOA), the text between them is rewritten from the [transcript](19-lecture-16-quantization-of-the-dirac-theory.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-16-apr-5-2023"></a>Lecture 16 (Apr. 5, 2023)

_Quantization of the Dirac theory: anticommutation relations, mode expansion, fermionic oscillators and the Pauli principle, single-particle states, spin and statistics, charge and antiparticles, correlation functions and the Feynman propagator of the Dirac field._

<a id="s-16-1"></a>

## 16.1 Recap: Canonical Structure of the Dirac Theory

<sup>[▶ 0:10](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=10s)</sup>

Last time, we started the quantization of the Dirac theory. In the Lagrangian density we can isolate the part with the time derivative:

<a id="eq-16.1"></a>

```math
\begin{aligned} \mathcal{L} &= - i \bar{\psi} ( \gamma^{\mu} \partial_{\mu} - m ) \psi \\ &= i \psi^{\dagger} \partial_{t} \psi - i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi \\ &= \pi_{\psi} \, \partial_{t} \psi - \mathcal{H} . \end{aligned} \qquad \text{(16.1)}
```

We interpret the factor in front of $`\partial_{t} \psi`$ as the canonical momentum conjugate to $`\psi`$, and the rest as the Hamiltonian density:

<a id="eq-16.2"></a>

```math
\pi_{\psi} = i \psi^{\dagger} , \qquad \mathcal{H} = i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi . \qquad \text{(16.2)}
```

Then we can proceed to quantize the theory: we write down the canonical quantization condition, expand $`\psi`$ in a complete set of solutions, and so on.

We recognized that if we do this in the standard way, imposing commutation relations, the Hamiltonian is unbounded from below: the total energy can be arbitrarily negative, and such a theory does not make sense. Also, with the standard quantization we would get a theory that is symmetric under the exchange of two particles, since their creation operators commute. That looks like a bosonic theory rather than a fermionic one.

There is a simple fix: **everywhere we replace the commutator by the anticommutator.**

<a id="s-16-2"></a>

## 16.2 Canonical Anticommutation Relations

<sup>[▶ 2:26](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=146s)</sup>

**(i)** Instead of the standard commutation relation we impose

<a id="eq-16.3"></a>

```math
\{ \psi_{\alpha} ( t , \vec{x} ) , \pi_{\beta} ( t , \vec{x}' ) \} = i \delta_{\alpha \beta} \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(16.3)}
```

Since $`\pi = i \psi^{\dagger}`$, this is the same as

<a id="eq-16.4"></a>

```math
\{ \psi_{\alpha} ( t , \vec{x} ) , \psi_{\beta}^{\dagger} ( t , \vec{x}' ) \} = \delta_{\alpha \beta} \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(16.4)}
```

The anticommutator is symmetric between its two entries, because it has a plus sign rather than a minus sign.

**Note: [(16.4)](#eq-16.4) is self-consistent.** Take the two fields at the same point, $`\vec{x} = \vec{x}'`$, and with the same index. The left-hand side is then $`\psi_{\alpha} \psi_{\alpha}^{\dagger} + \psi_{\alpha}^{\dagger} \psi_{\alpha}`$, a positive-definite quantity. The right-hand side is a delta function evaluated at zero; it is divergent, but it is also positive. So both sides are positive definite.

That this is consistent traces back to $`\pi = i \psi^{\dagger}`$. If we had $`\pi = - i \psi^{\dagger}`$ instead, there would be a contradiction: the left-hand side would be positive and the right-hand side negative. And the sign of $`\pi`$ traces back to the overall sign of $`\mathcal{L}`$ in [(16.1)](#eq-16.1). So the sign there is there for a reason. Classically, when we wrote the Lagrangian down, its overall sign was not important. Quantum mechanically, **the sign in $`\mathcal{L}`$ is important.**

From the questions:

- In ordinary quantum mechanics the classical limit $`\hbar \to 0`$ turns non-commuting $`x`$ and $`p`$ into commuting variables. Here, in the classical limit the fields become anticommuting variables. This is crucial when we later describe the path integral for fermions; we will discuss it in detail then.
- One can still consider the commutator of $`\psi`$ and $`\pi`$: they are two operators, and one can form whatever quantity one likes from them. But one cannot impose it, and there is no general rule for it. The general rule is the one we impose on the anticommutator.

<a id="s-16-3"></a>

## 16.3 Mode Expansion, Vacuum and Hamiltonian

<sup>[▶ 8:30](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=510s)</sup>

**(ii)** In the second step, as before, we expand $`\psi ( x )`$ in terms of the complete set of modes that we worked out [last time](18-lecture-15-classical-solutions-of-dirac-equations.md):

<a id="eq-16.5"></a>

```math
\psi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \sum_{s = 1 , 2} \left( a_{\vec{k}}^{( s )} \, u_{s} \, e^{i k \cdot x} + ( c_{\vec{k}}^{( s )} )^{\dagger} \, v_{s} \, e^{- i k \cdot x} \right) . \qquad \text{(16.5)}
```

Here $`u_{s} e^{i k \cdot x}`$ and $`v_{s} e^{- i k \cdot x}`$ are our complete set of solutions, and we expand $`\psi`$ in them with arbitrary coefficients. The coefficient of the second term is called $`c`$ now; last time we used $`b`$, but $`c`$ is the more common convention. As in the convention for the complex scalar, we put a dagger on it; whether one puts the dagger there is not important. Since $`\psi`$ is in general complex, the two coefficients do not have to be related to each other, just as for the complex scalar.

Quantum mechanically, $`a`$ and $`c`$ are operators. Plugging [(16.5)](#eq-16.5) into [(16.4)](#eq-16.4), we get the anticommutators among them:

<a id="eq-16.6"></a>

```math
\{ a_{\vec{k}}^{( r )} , ( a_{\vec{k}'}^{( s )} )^{\dagger} \} = \{ c_{\vec{k}}^{( r )} , ( c_{\vec{k}'}^{( s )} )^{\dagger} \} = ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) \, \delta_{r s} , \qquad \text{(16.6)}
```

with all other **anti**commutators zero. The story is the same as before, except that everywhere the commutator is replaced by the anticommutator.

We can still define the **vacuum** as the state annihilated by all the $`a`$ and $`c`$:

<a id="eq-16.7"></a>

```math
a_{\vec{k}}^{( s )} | 0 \rangle = c_{\vec{k}}^{( s )} | 0 \rangle = 0 \qquad \forall \, \vec{k} , \; s = 1 , 2 . \qquad \text{(16.7)}
```

The reason that this is the vacuum comes from the Hamiltonian. It is expressed in terms of $`\psi`$, so we can plug [(16.5)](#eq-16.5) in and work it out, straightforwardly, as we did for the scalar field; only the algebra is slightly more complicated. The result is

<a id="eq-16.8"></a>

```math
H = \int d^{3} x \, \mathcal{H} = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \sum_{s = 1 , 2} \left[ ( a_{\vec{k}}^{( s )} )^{\dagger} a_{\vec{k}}^{( s )} + ( c_{\vec{k}}^{( s )} )^{\dagger} c_{\vec{k}}^{( s )} \right] + E_{0} . \qquad \text{(16.8)}
```

As in the scalar case, there is a constant, the zero-point energy $`E_{0}`$; and as in the scalar case, it is divergent.

Now the Hamiltonian is positive definite, because there is a **plus** sign between the two terms in the bracket, rather than the minus sign that we get if we use commutation relations. This justifies calling $`| 0 \rangle`$ the vacuum: this state indeed has the lowest energy, given by $`E_{0}`$.

> [!NOTE]
> **Note by Claude.** The lecture does not show the calculation; it is problem 3 of [problem set 8](53-problem-set-8.md). By the Dirac equation $`H = i \int d^{3} x \, \psi^{\dagger} \partial_{t} \psi`$, and with [(16.5)](#eq-16.5) and $`u_{r}^{\dagger} u_{s} = v_{r}^{\dagger} v_{s} = 2 \omega_{\vec{k}} \delta_{r s}`$ this becomes $`\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \sum_{s} [ ( a_{\vec{k}}^{( s )} )^{\dagger} a_{\vec{k}}^{( s )} - c_{\vec{k}}^{( s )} ( c_{\vec{k}}^{( s )} )^{\dagger} ]`$. The anticommutator [(16.6)](#eq-16.6) turns $`- c \, c^{\dagger}`$ into $`+ c^{\dagger} c - ( 2 \pi )^{3} \delta^{( 3 )} ( 0 )`$; a commutator would turn it into $`- c^{\dagger} c - ( 2 \pi )^{3} \delta^{( 3 )} ( 0 )`$. With $`( 2 \pi )^{3} \delta^{( 3 )} ( 0 ) = V`$, the volume of space, the constant is $`E_{0} = - V \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, 2 \omega_{\vec{k}}`$: four oscillators for each $`\vec{k}`$ ($`a`$ and $`c`$, each with $`s = 1 , 2`$), and $`- \tfrac{1}{2} \omega_{\vec{k}}`$ from each of them.

<a id="s-16-4"></a>

## 16.4 Fermionic Oscillators and the Pauli Principle

<sup>[▶ 15:10](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=910s)</sup>

Two notes on this result.

**1) The quantized field consists of an infinite number of "harmonic oscillators".** This is as in the scalar case, but now "harmonic oscillator" needs quotes: these oscillators are defined in terms of anticommutators rather than commutators. We call them **fermionic** oscillators, for reasons that will be clear very soon. For each $`\vec{k}`$ and each value of $`s`$ there is one oscillator generated by $`a`$ and one generated by $`c`$.

Each fermionic oscillator contributes to the ground state energy $`E_{0}`$. Recall that in the scalar case each oscillator contributes $`\tfrac{1}{2} \omega_{\vec{k}}`$. Here each fermionic oscillator contributes $`- \tfrac{1}{2} \omega_{\vec{k}}`$: the opposite sign from the standard harmonic oscillator.

**2) A fermionic oscillator can be excited only once.** Look at just one of the oscillators, for any choice of $`\vec{k}`$ and $`s`$. It satisfies

<a id="eq-16.9"></a>

```math
\{ a , a^{\dagger} \} = 1 , \qquad \{ a , a \} = \{ a^{\dagger} , a^{\dagger} \} = 0 . \qquad \text{(16.9)}
```

This defines a fermionic harmonic oscillator. The anticommutator of $`a^{\dagger}`$ with itself being zero tells us that $`( a^{\dagger} )^{2} = 0`$, and likewise $`a^{2} = 0`$. So the oscillator has only two states:

<a id="eq-16.10"></a>

```math
| 0 \rangle , \qquad a^{\dagger} | 0 \rangle ; \qquad ( a^{\dagger} )^{2} | 0 \rangle = 0 . \qquad \text{(16.10)}
```

This is precisely the **Pauli principle**. Acting twice with the same $`( a_{\vec{k}}^{( s )} )^{\dagger}`$ would put two particles into the same state: with the same $`\vec{k}`$ and the same $`s`$, all their quantum numbers are the same. The result is identically zero. No two particles can be in the same state.

We conclude that $`( a_{\vec{k}}^{( s )} )^{\dagger}`$ and $`( c_{\vec{k}}^{( s )} )^{\dagger}`$ **create fermions**: particles that obey the Pauli principle.

<a id="s-16-5"></a>

## 16.5 Single-Particle States

<sup>[▶ 21:30](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=1290s)</sup>

**16.5.1 Particles and Antiparticles**

As before, we define the single-particle states by acting once with a creation operator, with the same normalization factor as in the scalar case:

<a id="eq-16.11"></a>

```math
\begin{aligned} | \vec{k} , s \rangle &\equiv \sqrt{2 \omega_{\vec{k}}} \, ( a_{\vec{k}}^{( s )} )^{\dagger} | 0 \rangle \qquad \text{(particle)} , \\ | \vec{k} , \bar{s} \rangle &\equiv \sqrt{2 \omega_{\vec{k}}} \, ( c_{\vec{k}}^{( s )} )^{\dagger} | 0 \rangle \qquad \text{(antiparticle)} . \end{aligned} \qquad \text{(16.11)}
```

As in the scalar case, $`\vec{k}`$ can be interpreted as the momentum (checked below), and $`s`$ as some kind of polarization. We call the state created by $`a^{\dagger}`$ a particle and the state created by $`c^{\dagger}`$ an antiparticle. The bar over $`s`$ only distinguishes the two: $`s`$ is the polarization of the particle, $`\bar{s}`$ the polarization of the antiparticle.

Each of them has two polarizations, $`s = 1 , 2`$, and all of them satisfy

<a id="eq-16.12"></a>

```math
k^{2} = - m^{2} . \qquad \text{(16.12)}
```

**16.5.2 Momentum**

<sup>[▶ 24:30](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=1470s)</sup>

We have already talked about the Hamiltonian. We can also find the Noether charge for spatial translations (in [problem set 8](53-problem-set-8.md) you work out the stress tensor). It is

<a id="eq-16.13"></a>

```math
\vec{P} = \int d^{3} \vec{x} \; \psi^{\dagger} ( - i \nabla ) \psi = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \vec{k} \sum_{s = 1 , 2} \left( a^{\dagger} a + c^{\dagger} c \right) , \qquad \text{(16.13)}
```

where the second form follows by plugging in [(16.5)](#eq-16.5), and $`a^{\dagger} a`$ and $`c^{\dagger} c`$ are short for the same combinations as in [(16.8)](#eq-16.8). We see immediately that the two states [(16.11)](#eq-16.11) are eigenstates of the momentum operator with eigenvalue $`\vec{k}`$. This justifies calling them momentum eigenstates.

**16.5.3 Normalization**

<sup>[▶ 26:20](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=1580s)</sup>

These states are plane waves. Their normalization can be checked just by using the anticommutation relations:

<a id="eq-16.14"></a>

```math
\begin{aligned} \langle \vec{k} , s | \vec{k}' , r \rangle &= 2 \omega_{\vec{k}} \, \delta_{r s} \, ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \\ \langle \vec{k} , \bar{s} | \vec{k}' , \bar{r} \rangle &= \text{the same} , \\ \langle \vec{k} , r | \vec{k}' , \bar{s} \rangle &= 0 . \end{aligned} \qquad \text{(16.14)}
```

The overlap between a particle and an antiparticle is always zero, because the anticommutator between $`a`$ and $`c^{\dagger}`$ is always zero: the two are always orthogonal.

**16.5.4 Spin and Statistics**

<sup>[▶ 27:50](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=1670s)</sup>

Two further notes.

1. **Spin $`\tfrac{1}{2}`$.** Each particle is a fermion, and it has two components. So we guess that these must be spin-$`\tfrac{1}{2}`$ particles. This can be checked explicitly. The theory is Lorentz invariant, so we can construct the Noether charges associated with Lorentz transformations, and from them the angular momentum operator. Then one finds that $`| \vec{k} , s \rangle`$ and $`| \vec{k} , \bar{s} \rangle`$ indeed have the eigenvalues of spin-$`\tfrac{1}{2}`$ particles. This is in [problem set 8](53-problem-set-8.md). It is a somewhat non-trivial calculation, but an instructive one: it is satisfying to see with your own eyes, from your own calculation, that the spin is $`\tfrac{1}{2}`$.

2. **The spin-statistics theorem.** More generally, one can prove a theorem, which we will not prove here. Half-integer spin fields (not only spin $`\tfrac{1}{2}`$, but also $`\tfrac{3}{2}`$, $`\tfrac{5}{2}`$, and so on; the Dirac field is the simplest of them) can only be quantized using anticommutators. They then obey the Pauli principle, and **Fermi–Dirac statistics**: the wave function gets a minus sign when two particles are exchanged. In contrast, integer-spin fields, such as a scalar, or the photon, which has spin one, can be consistently quantized using commutators. They obey **Bose–Einstein statistics**: the wave function remains symmetric when two particles are exchanged. This is very general.

From the questions:

- Are there other ways to quantize a field? In 2+1 dimensions, which is very special, there are more general statistics than those of bosons and fermions: things in between, called anyons. They were proposed by our colleague Frank Wilczek in the early 1980s. At the beginning it sounded like a fantasy, but later they found many important applications in condensed matter physics.
- The value spin $`\tfrac{1}{2}`$ can be guessed from the two components, but it is found by working out the eigenvalues of the angular momentum operator. Fields of higher half-integer spin have more components. One can write down equations analogous to the Dirac equation for spin $`\tfrac{3}{2}`$, $`\tfrac{5}{2}`$, in principle for any spin; in the end it boils down to group theory.
- Do we know that the operators $`c`$ behave as we want, and what the spectrum is? Yes: once the anticommutators are specified, everything is fixed. Each $`a^{\dagger}`$ or $`c^{\dagger}`$ creates one particle, and the energy spectrum follows from [(16.8)](#eq-16.8).
- Can there be a theory of spin-$`\tfrac{1}{2}`$ particles without antiparticles? This is the Holy Grail of neutrino physics, and also of condensed matter physics and quantum computation: people have been looking for Majorana fermions. They are the counterpart of the real scalar, while what we have here is the counterpart of the complex scalar. We will be able to define something like a real fermion, which is its own antiparticle; we talk about it later.
- Do these particles still obey the uncertainty relation, now that there are no commutation relations of position and momentum? Even in the boson case, our commutation relations are not between position and momentum. They are between the field and its conjugate momentum; there is no position operator any more. To get a single-particle wave function and a single-particle wave equation, one has to take the non-relativistic limit.
- How do we know that the solutions in [(16.5)](#eq-16.5) form a complete set? The Dirac equation is a linear equation. A Fourier transform converts it into an algebraic equation, and for an algebraic equation we know when we have found all the solutions.

<a id="s-16-6"></a>

## 16.6 Charge: Particles and Antiparticles

<sup>[▶ 39:05](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=2345s)</sup>

In what sense are the two kinds of states "anti" to each other? (Which of the two we call the particle is just a convention.) The situation is very similar to the complex scalar. There, the reason we called one a particle and the other an antiparticle was that they have the same mass and the same spin (spin 0 in that case), but opposite charge. Here we can also define a charge.

**16.6.1 From a Probability Current to a Noether Current**

Recall [problem set 7](51-problem-set-7.md), from when we first talked about the Dirac equation. If we treat the Dirac equation as a wave equation, then, as we did for the Schrödinger equation, we can derive a conserved current,

<a id="eq-16.15"></a>

```math
\partial_{\mu} j^{\mu} = 0 , \qquad j^{\mu} = - \bar{\psi} \gamma^{\mu} \psi , \qquad j^{0} = \psi^{\dagger} \psi . \qquad \text{(16.15)}
```

The current is fixed up to a sign; we choose the minus sign. Its zeroth component $`\psi^{\dagger} \psi`$ is then manifestly positive, as a classical function. As mentioned before, this was Dirac's main motivation for writing down his equation: he was looking for a probability current with a positive probability density. So $`j^{0}`$ is positive definite classically, when the Dirac equation is treated as a wave equation.

But now we do not think of the Dirac equation as a wave equation; we treat it as a field theory. As a field theory, it has the action

<a id="eq-16.16"></a>

```math
S = - i \int d^{4} x \; \bar{\psi} ( \gamma^{\mu} \partial_{\mu} - m ) \psi . \qquad \text{(16.16)}
```

This action has an obvious symmetry, similar to that of the complex boson: we can rotate $`\psi`$ by a constant phase,

<a id="eq-16.17"></a>

```math
\psi \to \psi \, e^{i \alpha} , \qquad \bar{\psi} \to e^{- i \alpha} \, \bar{\psi} . \qquad \text{(16.17)}
```

The action is obviously invariant if $`\alpha`$ is a constant. A symmetry of rotation by a phase is a **U(1) symmetry**. By Noether's theorem, there must then be a conserved current corresponding to this phase rotation. Without doing any calculation one can already guess what it is: if you work out the Noether current, you find just [(16.15)](#eq-16.15).

So now, rather than interpreting $`j^{\mu}`$ as a probability current and $`j^{0}`$ as a probability density, we interpret $`j^{\mu}`$ as the conserved current of the U(1) symmetry, and its zeroth component $`j^{0}`$ as a **charge density**, as we did in the scalar case.

**16.6.2 The Charge Operator**

<sup>[▶ 44:30](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=2670s)</sup>

The total conserved charge is the integral of $`j^{0}`$ over all space. Naively this is a positive-definite quantity. But if we plug in the expansion [(16.5)](#eq-16.5) of $`\psi`$, we find

<a id="eq-16.18"></a>

```math
Q = \int d^{3} x \; j^{0} = \int d^{3} x \; \psi^{\dagger} \psi = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \sum_{s} \left( ( a_{\vec{k}}^{( s )} )^{\dagger} a_{\vec{k}}^{( s )} - ( c_{\vec{k}}^{( s )} )^{\dagger} c_{\vec{k}}^{( s )} \right) + Q_{0} , \qquad \text{(16.18)}
```

where $`Q_{0}`$ is an infinite constant, just as $`E_{0}`$ is an infinite constant in the energy.

> [!NOTE]
> **Note by Claude.** The step that the lecture skips is like the one for $`H`$: with [(16.5)](#eq-16.5), $`\int d^{3} x \, \psi^{\dagger} \psi = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \sum_{s} [ ( a_{\vec{k}}^{( s )} )^{\dagger} a_{\vec{k}}^{( s )} + c_{\vec{k}}^{( s )} ( c_{\vec{k}}^{( s )} )^{\dagger} ]`$, which is manifestly positive. Moving $`c^{\dagger}`$ to the left with [(16.6)](#eq-16.6) gives $`- c^{\dagger} c + ( 2 \pi )^{3} \delta^{( 3 )} ( 0 )`$. This is where the minus sign comes from, and $`Q_{0} = 2 V \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}}`$ with $`V = ( 2 \pi )^{3} \delta^{( 3 )} ( 0 )`$ the volume of space: positive and infinite.

We define the quantum operator $`Q`$ by forgetting about this infinite constant, that is, by the first term of [(16.18)](#eq-16.18) alone. Then, since $`a`$ and $`c`$ stand on the right,

<a id="eq-16.19"></a>

```math
Q | 0 \rangle = 0 : \qquad \text{(16.19)}
```

the vacuum has zero charge.

Now something interesting has happened. Naively, $`\int d^{3} x \, \psi^{\dagger} \psi`$ is positive definite. But this quantity by itself is divergent, and when something is divergent, saying that it is positive definite does not mean very much. To make it finite, we define it so that the vacuum has zero charge. Once the infinite constant is thrown away, $`Q`$ can be either positive or negative. This is the magic of throwing away infinite constants: a positive quantity can be made into one of arbitrary sign.

But this is a good thing. Because of the sign difference between the $`a`$ and the $`c`$ terms, acting with $`Q`$ on the single-particle states gives

<a id="eq-16.20"></a>

```math
\begin{aligned} Q \, | \vec{k} , s \rangle &= | \vec{k} , s \rangle , \qquad &&\text{charge } + 1 , \\ Q \, | \vec{k} , \bar{s} \rangle &= - | \vec{k} , \bar{s} \rangle , \qquad &&\text{charge } - 1 . \end{aligned} \qquad \text{(16.20)}
```

So for the particle and the antiparticle everything else is the same: they have the same mass and the same spin $`\tfrac{1}{2}`$, and they differ only by having **opposite charge**. That is why we call one of them the particle and the other the antiparticle.

**16.6.3 The Electron and the Positron**

<sup>[▶ 51:58](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=3118s)</sup>

Applied to the electron, $`Q`$ can be interpreted, up to a sign and a unit, as the **electric charge**. We will see later that this is the charge that couples to electromagnetism.

It is a very important fact that the Dirac theory, taken as the theory of the electron, **predicts that the electron $`e^{-}`$ has an antiparticle $`e^{+}`$**, with the same mass and spin but the opposite charge.

When Dirac wrote down this theory, around 1929 or 1930, there was no $`e^{+}`$ yet; people knew only the electron. Dirac had all the wrong motivations for writing down his theory (he tried to treat it as a wave equation, and so on), but somehow he correctly found that the theory predicts another, positively charged particle. At that time, predicting a new particle was considered crazy. (Twenty years later people tried to predict one particle a day; it became a fashion.) We will not explain how he arrived at the prediction; he tried to understand the wave equation and concluded that there must be an antiparticle. At the beginning he was a little afraid that people would call him crazy, so he said that this particle may be the proton, which was known at the time. But of course he should have known immediately that the proton does not have the same mass as the electron, so it cannot be the proton, and he quickly gave up that idea. In 1931 he changed his mind and said that it is a new particle. Luckily, already in 1932, Anderson discovered in cosmic rays a new particle with exactly the same mass as the electron but the opposite charge. So this became a very happy story.

From the questions:

- Can $`j^{0}`$ still be interpreted as a probability? No. There is no probability interpretation any more; that exists only when the Dirac equation is treated as a wave equation. In the field theory, $`Q`$ is just some charge that the particles can carry. It has nothing to do with probability.
- Does the fact that $`Q_{0}`$ is positive break the symmetry between particles and antiparticles? No. One always has to choose a reference, because particles and antiparticles are created out of the vacuum. If we keep $`Q_{0}`$, the vacuum has the charge $`Q_{0}`$; a particle still increases the charge by 1, and an antiparticle decreases it by 1. This aspect is the same. For convenience we choose the vacuum to have zero charge.
- How can charge be defined without a force or a force carrier? The concept of charge is independent of the force, even though one is used to meeting the two together. A charge by itself is just a quantum number. This will become clearer when we talk about the Maxwell theory and couple the Dirac field to it.
- Where does the value of the charge come from, if it is just $`\pm 1`$ here? There is a unit: $`j^{\mu}`$ can be multiplied by an arbitrary constant, and that defines the unit of the charge. The unit has to be determined by experiment.
- Why is $`\psi`$ complex? When Dirac first wrote the equation down, he treated it as a wave equation, and a wave function is complex; he did not even try to make it real. It turns out that writing a real version requires a little more effort. That had to wait for Majorana, who discovered it; we describe it later, perhaps in the next lecture.
- So this framework describes a charged spin-$`\tfrac{1}{2}`$ particle. A spin-$`\tfrac{1}{2}`$ particle without charge is a Majorana fermion. It is built from this framework, with a little more elaboration.

<a id="s-16-7"></a>

## 16.7 Correlation Functions

<sup>[▶ 59:35](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=3575s)</sup>

Having quantized the theory, we can now talk about the correlation functions of the Dirac field.

**16.7.1 Wightman Functions**

We first look at the Wightman function, without any time ordering. We define

<a id="eq-16.21"></a>

```math
D_{+}^{\alpha \beta} ( x - y ) \equiv \langle 0 | \psi_{\alpha} ( x ) \, \bar{\psi}_{\beta} ( y ) | 0 \rangle , \qquad \text{(16.21)}
```

which, because of translation symmetry, depends only on $`x - y`$. (One can also exchange the two fields; that is called $`D_{-}`$, below.) This is a two-point correlation function of two fermionic fields. We plug in the expansion [(16.5)](#eq-16.5) for each of them and work it out as we did for the boson. An intermediate step is

<a id="eq-16.22"></a>

```math
D_{+}^{\alpha \beta} ( x - y ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} \sum_{s = 1 , 2} u_{s}^{\alpha} \, \bar{u}_{s}^{\beta} \; e^{i k \cdot ( x - y )} . \qquad \text{(16.22)}
```

The sum over $`s`$ here is an object that we discussed [last lecture](18-lecture-15-classical-solutions-of-dirac-equations.md): it is the projector onto the space of the positive-energy solutions, the $`u`$ solutions, and it is given by

<a id="eq-16.23"></a>

```math
\sum_{s = 1 , 2} u_{s} \, \bar{u}_{s} = i ( i {k\!\!\!/} + m ) . \qquad \text{(16.23)}
```

Plugging this in,

<a id="eq-16.24"></a>

```math
\begin{aligned} D_{+}^{\alpha \beta} ( x - y ) &= \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} \; i ( i {k\!\!\!/} + m )_{\alpha \beta} \; e^{i k \cdot ( x - y )} \\ &= i ( {\partial\!\!\!/}_{x} + m )_{\alpha \beta} \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} \; e^{i k \cdot ( x - y )} \\ &= i ( {\partial\!\!\!/}_{x} + m )_{\alpha \beta} \; G_{+} ( x - y ) . \end{aligned} \qquad \text{(16.24)}
```

Here $`i ( i {k\!\!\!/} + m )`$ is a matrix, of which we take the $`\alpha \beta`$ component. In the second line we have used that in a Fourier transform any factor of $`k`$ in the integrand can be taken outside as a differential operator: a derivative with respect to $`x`$ brings down a factor of $`i k`$, so $`i {k\!\!\!/}`$ can be replaced by $`{\partial\!\!\!/}_{x}`$, with the derivative acting on $`x`$. And the remaining integral is one we recognize: it is the Wightman function of a scalar field,

<a id="eq-16.25"></a>

```math
G_{+} ( x - y ) = \langle 0 | \phi ( x ) \, \phi^{\dagger} ( y ) | 0 \rangle \quad \text{of a complex scalar } \phi . \qquad \text{(16.25)}
```

So there is a very nice relation between the Wightman function of the complex scalar and the fermionic one: they differ just by the factor $`i ( {\partial\!\!\!/}_{x} + m )`$.

**16.7.2 The Other Order and the Retarded Function**

<sup>[▶ 1:06:20](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=3980s)</sup>

Similarly one can work out the other correlation functions; we only write down the results. Exchanging the order of the two fields (in general they do not commute) defines

<a id="eq-16.26"></a>

```math
D_{-}^{\alpha \beta} ( x - y ) = \langle 0 | \bar{\psi}_{\beta} ( y ) \, \psi_{\alpha} ( x ) | 0 \rangle = - i ( {\partial\!\!\!/}_{x} + m )_{\alpha \beta} \; G_{-} ( x - y ) , \qquad \text{(16.26)}
```

where $`G_{-}`$ is again defined as for the scalar field, with the two fields exchanged.

For the **retarded** function, we now use the anticommutator, rather than the commutator that we used when we defined the retarded function of a scalar:

<a id="eq-16.27"></a>

```math
D_{R}^{\alpha \beta} = \theta ( x^{0} - y^{0} ) \, \langle 0 | \{ \psi_{\alpha} ( x ) , \bar{\psi}_{\beta} ( y ) \} | 0 \rangle = i ( {\partial\!\!\!/}_{x} + m )_{\alpha \beta} \; G_{R} ( x - y ) , \qquad \text{(16.27)}
```

with $`G_{R}`$ the corresponding retarded two-point function of the scalar.

**16.7.3 The Feynman Function**

<sup>[▶ 1:08:00](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=4080s)</sup>

Finally, we define the time-ordered function, the Feynman function:

<a id="eq-16.28"></a>

```math
D_{F}^{\alpha \beta} ( x - y ) = \langle 0 | T \, \psi_{\alpha} ( x ) \, \bar{\psi}_{\beta} ( y ) | 0 \rangle \equiv \begin{cases} \langle 0 | \psi_{\alpha} ( x ) \, \bar{\psi}_{\beta} ( y ) | 0 \rangle , & x^{0} > y^{0} , \\ - \langle 0 | \bar{\psi}_{\beta} ( y ) \, \psi_{\alpha} ( x ) | 0 \rangle , & y^{0} > x^{0} . \end{cases} \qquad \text{(16.28)}
```

Again, for fermionic fields everything that was commuting is replaced by anticommuting, and this holds for the time ordering too. If $`x^{0}`$ is greater than $`y^{0}`$, we maintain the order. When $`y^{0}`$ is greater than $`x^{0}`$, we exchange the order of the two fields, and now **for fermions we add an extra minus sign**. For bosons there would be no such sign.

One can then show that

<a id="eq-16.29"></a>

```math
D_{F}^{\alpha \beta} ( x - y ) = i ( {\partial\!\!\!/}_{x} + m )_{\alpha \beta} \; G_{F} ( x - y ) , \qquad \text{(16.29)}
```

with $`G_{F}`$ the Feynman function of the scalar.

> [!NOTE]
> **Note by Claude.** How [(16.27)](#eq-16.27) and [(16.29)](#eq-16.29) follow, which the lecture does not show. By the definitions, $`D_{R} = \theta ( x^{0} - y^{0} ) ( D_{+} + D_{-} )`$ and $`D_{F} = \theta ( x^{0} - y^{0} ) D_{+} - \theta ( y^{0} - x^{0} ) D_{-}`$. With [(16.24)](#eq-16.24) and [(16.26)](#eq-16.26) these are $`\theta ( x^{0} - y^{0} ) \, i ( {\partial\!\!\!/}_{x} + m ) ( G_{+} - G_{-} )`$ and $`\theta ( x^{0} - y^{0} ) \, i ( {\partial\!\!\!/}_{x} + m ) G_{+} + \theta ( y^{0} - x^{0} ) \, i ( {\partial\!\!\!/}_{x} + m ) G_{-}`$: the minus sign in [(16.26)](#eq-16.26) makes the anticommutator of the fermions into the commutator of the scalars, and cancels the minus sign of the fermionic time ordering. The scalar functions are $`G_{R} = \theta ( x^{0} - y^{0} ) ( G_{+} - G_{-} )`$ and $`G_{F} = \theta ( x^{0} - y^{0} ) G_{+} + \theta ( y^{0} - x^{0} ) G_{-}`$. Moving $`{\partial\!\!\!/}_{x}`$ to the left of the $`\theta`$ functions costs, in both cases, the term $`- i \gamma^{0} \delta ( x^{0} - y^{0} ) [ G_{+} ( x - y ) - G_{-} ( x - y ) ]`$, which is zero because $`G_{+} = G_{-}`$ at equal times (there $`\phi`$ and $`\phi^{\dagger}`$ commute). For $`D_{F}`$ this is problem 2 of [problem set 9](55-problem-set-9.md).

**16.7.4 The Feynman Propagator in Momentum Space**

<sup>[▶ 1:10:30](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=4230s)</sup>

For Feynman diagrams, exactly as discussed before, we often need the expression in momentum space. $`D_{F}`$ is a function of $`x - y`$, and we Fourier transform in $`x - y`$ to get $`D_{F} ( k )`$. From now on we suppress the indices $`\alpha \beta`$ and treat $`D_{F}`$ as a matrix in spinor space.

The Fourier transform of [(16.29)](#eq-16.29) is easy. The derivative $`{\partial\!\!\!/}_{x}`$ just becomes $`i {k\!\!\!/}`$, and for $`G_{F}`$ we plug in the expression of the scalar propagator ([(7.9)](10a-lecture-7-notes.md#eq-7.9)):

<a id="eq-16.30"></a>

```math
D_{F} ( k ) = i ( i {k\!\!\!/} + m ) \, \frac{- i}{k^{2} + m^{2} - i \epsilon} . \qquad \text{(16.30)}
```

The first factor is a matrix, the second a c-number. Now recall the formula that we discussed last time,

<a id="eq-16.31"></a>

```math
( i {k\!\!\!/} + m ) ( i {k\!\!\!/} - m ) = - k^{2} - m^{2} = ( - k^{2} - m^{2} ) \, \mathbf{1}_{4 \times 4} . \qquad \text{(16.31)}
```

The left-hand side is a product of two matrices; the right-hand side is a number times the identity matrix. So $`k^{2} + m^{2}`$ in [(16.30)](#eq-16.30) is essentially the product of these two matrices: up to a constant, $`i {k\!\!\!/} + m`$ and $`i {k\!\!\!/} - m`$ are inverse matrices of each other. Using this in [(16.30)](#eq-16.30), we can rewrite $`D_{F} ( k )`$ as the inverse of a matrix. We conclude with the key expression in momentum space, which will be used over and over:

<a id="eq-16.32"></a>

```math
\boxed{ \; D_{F} ( k ) = \frac{1}{- i {k\!\!\!/} + m - i \epsilon} \; } \qquad \text{(16.32)}
```

It is a matrix: the inverse of the matrix $`- i {k\!\!\!/} + m - i \epsilon`$.

From the questions:

- The Feynman function is still a Green's function: the Dirac operator acting on it gives a delta function.
- The $`\epsilon`$ is the same as before. Whether one writes $`m^{2} - i \epsilon`$ or $`m - i \epsilon`$, it is the same thing; here there is only one factor of $`m`$.

This concludes our discussion of the quantization of the Dirac theory.

<a id="s-16-8"></a>

## 16.8 Next Topic: Chiral Fermions and Majorana Fermions

<sup>[▶ 1:15:10](https://www.youtube.com/watch?v=2tq6-8OGNOA&t=4510s)</sup>

We go on to the next topic, which has already come up in the questions several times. There are only a couple of minutes left, enough to motivate it.

What we have discussed so far is normally called a **Dirac spinor**: it transforms under Lorentz transformations in such a way that the Dirac equation is covariant. A Dirac spinor has four complex components, that is, eight real components: altogether eight independent variables. It is natural to ask whether the Dirac spinor can be reduced to a smaller set of variables that still gives rise to an equation transforming covariantly under Lorentz transformations.

The answer is yes, and there are two ways of doing it:

- **chiral fermions**, which have a two-component complex vector, so altogether four real components;
- **Majorana fermions**, which have four real components.

We discuss them next time.

---

[← Lecture 15 Notes](18a-lecture-15-notes.md) · [Contents](00-contents.md) · [Lecture 16: transcript](19-lecture-16-quantization-of-the-dirac-theory.md) · [Lecture 17 Notes →](20a-lecture-17-notes.md)
