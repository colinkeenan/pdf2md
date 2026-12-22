<!-- pdf2md:added -->
[← Lecture 3 Notes](06a-lecture-3-notes.md) · [Contents](00-contents.md) · [Lecture 4: transcript](07-lecture-4-canonical-quantization-of-a-free-scalar-field-theory.md) · [Lecture 5 Notes →](08a-lecture-5-notes.md)

---

# Lecture 4 Notes

<sup>Lecture 4 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=ryATZC_2ytw), the text between them is rewritten from the [transcript](07-lecture-4-canonical-quantization-of-a-free-scalar-field-theory.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-4-feb-15-2023"></a>Lecture 4 (Feb. 15, 2023)

_Canonical quantization of a free scalar field theory: the Hamiltonian and other conserved charges in terms of oscillators, vacuum energy, structure of the Hilbert space, the role of Noether charges._

<a id="s-4-1"></a>

## 4.1 Recap: The Quantized Free Scalar Field

<sup>[▶ 0:11](https://www.youtube.com/watch?v=ryATZC_2ytw&t=11s)</sup>

Last time, we quantized the free real scalar field theory with action

<a id="eq-4.1"></a>

```math
S = \int d^{4}x \left( - \frac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} \right) . \qquad \text{(4.1)}
```

> [!NOTE]
> **Note by Claude.** The board has $`- m^{2} \phi^{2}`$ for the second term, without the $`\tfrac{1}{2}`$. The $`\tfrac{1}{2}`$ is what agrees with [(4.2)](#eq-4.2) and [(4.3)](#eq-4.3), and it is how the Lagrangian is written in [problem set 2](41-problem-set-2.md), equation (21).

The canonical momentum density and the Hamiltonian density are

<a id="eq-4.2"></a>

```math
\pi = \partial_{t} \phi , \qquad \mathcal{H} = \frac{1}{2} \pi^{2} + \frac{1}{2} ( \nabla \phi )^{2} + \frac{1}{2} m^{2} \phi^{2} , \qquad \text{(4.2)}
```

and the classical equation of motion is

<a id="eq-4.3"></a>

```math
\partial^{2} \phi - m^{2} \phi = 0 . \qquad \text{(4.3)}
```

In the quantum theory, [(4.3)](#eq-4.3) is an equation for the operator $`\hat{\phi}`$. Its most general solution can be written as

<a id="eq-4.4"></a>

```math
\hat{\phi} ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{\vec{k}} \, u_{\vec{k}} ( x ) + a_{\vec{k}}^{\dagger} \, u_{\vec{k}}^{*} ( x ) \right] , \qquad \text{(4.4)}
```

where the factor $`1 / \sqrt{2 \omega_{\vec{k}}}`$ is a convention, and

<a id="eq-4.5"></a>

```math
u_{\vec{k}} ( x ) = e^{- i \omega_{\vec{k}} t + i \vec{k} \cdot \vec{x}} , \qquad \omega_{\vec{k}} = \sqrt{\vec{k}^{2} + m^{2}} , \qquad \text{(4.5)}
```

is a complete set of solutions of [(4.3)](#eq-4.3). The operators $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$ are the integration constants of the operator equation; they are constant operators. From now on we suppress the hats: $`\phi`$, $`\pi`$ and $`a_{\vec{k}}`$ should always be read as quantum operators.

The conjugate momentum density $`\pi = \partial_{t} \phi`$ is found from [(4.4)](#eq-4.4) by taking the time derivative. We then impose the canonical commutation relations

<a id="eq-4.6"></a>

```math
\begin{aligned} [ \phi ( t , \vec{x} ) , \phi ( t , \vec{x}' ) ] &= [ \pi ( t , \vec{x} ) , \pi ( t , \vec{x}' ) ] = 0 , \\ [ \phi ( t , \vec{x} ) , \pi ( t , \vec{x}' ) ] &= i \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \end{aligned} \qquad \text{(4.6)}
```

This is where we stopped last time. Inserting the expressions for $`\phi`$ and $`\pi`$ into [(4.6)](#eq-4.6) gives the commutation relations among the integration constants:

<a id="eq-4.7"></a>

```math
\begin{aligned} [ a_{\vec{k}} , a_{\vec{k}'} ] &= [ a_{\vec{k}}^{\dagger} , a_{\vec{k}'}^{\dagger} ] = 0 , \\ [ a_{\vec{k}} , a_{\vec{k}'}^{\dagger} ] &= ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) . \end{aligned} \qquad \text{(4.7)}
```

These look like the commutation relations of an infinite number of harmonic oscillators, each labeled by the continuous numbers $`\vec{k}`$: [(4.7)](#eq-4.7) is the continuum generalization of the standard $`[ a , a^{\dagger} ] = 1`$, and the oscillators are independent, because for $`\vec{k} \neq \vec{k}'`$ the delta function vanishes and the operators commute.

Commutation relations alone do not yet tell us that we have harmonic oscillators. To see the oscillators, we need to calculate the Hamiltonian.

<a id="s-4-2"></a>

## 4.2 The Hamiltonian

<sup>[▶ 5:45](https://www.youtube.com/watch?v=ryATZC_2ytw&t=345s)</sup>

We insert the expressions for $`\phi`$ and $`\pi`$ into the Hamiltonian. The calculation is straightforward: since the integrand is built from plane waves, the spatial integral can be done and gives delta functions in momentum space, which reduce everything to a single integral over $`\vec{k}`$. The result is

<a id="eq-4.8"></a>

```math
\begin{aligned} H = \int d^{3} \vec{x} \, \mathcal{H} &= \frac{1}{2} \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \left( a_{\vec{k}}^{\dagger} a_{\vec{k}} + a_{\vec{k}} a_{\vec{k}}^{\dagger} \right) \\ &= \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \left( a_{\vec{k}}^{\dagger} a_{\vec{k}} + \frac{1}{2} [ a_{\vec{k}} , a_{\vec{k}}^{\dagger} ] \right) . \end{aligned} \qquad \text{(4.8)}
```

This is the standard expression for a harmonic oscillator, summed (the integral is like a sum) over a continuum of oscillators, each with frequency $`\omega_{\vec{k}}`$ and labeled by $`\vec{k}`$. In the second line we have used the standard trick of writing the two terms as $`a^{\dagger} a`$ plus a commutator. For a single oscillator the commutator is $`1`$, and one gets the familiar $`\omega ( a^{\dagger} a + \tfrac{1}{2} )`$. Here we write

<a id="eq-4.9"></a>

```math
H = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \, a_{\vec{k}}^{\dagger} a_{\vec{k}} + E_{0} , \qquad \text{(4.9)}
```

where $`E_{0}`$ is the sum of the zero-point energies of all the oscillators. The tricky thing is the commutator: setting $`\vec{k}' = \vec{k}`$ in [(4.7)](#eq-4.7) gives not $`1`$ but a delta function at zero,

<a id="eq-4.10"></a>

```math
E_{0} = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \frac{1}{2} \omega_{\vec{k}} \, ( 2 \pi )^{3} \delta_{( k )}^{( 3 )} ( 0 ) . \qquad \text{(4.10)}
```

There are two kinds of delta functions in this subject, in coordinate space and in momentum space; the subscript $`( k )`$ says that this is the delta function at zero in $`k`$-space. $`E_{0}`$ is the **zero-point energy**. It is divergent; we come back to it in [Section 4.4](#s-4-4).

> [!NOTE]
> **Note by Claude.** The lecture does not write out $`\pi`$ or the calculation ("after some minutes"). From [(4.4)](#eq-4.4), $`\pi ( x ) = - i \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \sqrt{\frac{\omega_{\vec{k}}}{2}} \left[ a_{\vec{k}} \, u_{\vec{k}} ( x ) - a_{\vec{k}}^{\dagger} \, u_{\vec{k}}^{*} ( x ) \right]`$. In $`\int d^{3} \vec{x} \, \mathcal{H}`$ the terms with $`a_{\vec{k}} a_{- \vec{k}} \, e^{- 2 i \omega_{\vec{k}} t}`$ (and their conjugates) come with the factor $`( - \omega_{\vec{k}}^{2} + \vec{k}^{2} + m^{2} ) / 4 \omega_{\vec{k}} = 0`$, and the terms with $`a_{\vec{k}}^{\dagger} a_{\vec{k}} + a_{\vec{k}} a_{\vec{k}}^{\dagger}`$ with $`( \omega_{\vec{k}}^{2} + \vec{k}^{2} + m^{2} ) / 4 \omega_{\vec{k}} = \omega_{\vec{k}} / 2`$. This is how the time dependence of remark (1) below drops out.

**Remarks**

1. **No time dependence.** Both $`\phi`$ and $`\pi`$ depend on time explicitly, and in $`H`$ we integrate only over space, yet [(4.8)](#eq-4.8) has no time dependence: it cancels in the calculation. It must, since the theory is symmetric under time translations and $`H`$ is the conserved quantity of that symmetry. The integration over space is crucial here: only the total Hamiltonian is conserved, not the Hamiltonian density.

2. **The quantum field theory of $`\phi`$ reduces to a system of a continuum of harmonic oscillators**, labeled by $`\vec{k}`$, with frequencies $`\omega_{\vec{k}} = \sqrt{\vec{k}^{2} + m^{2}}`$. As mentioned last time, this is not surprising if one thinks of the field theory as the continuum limit of a chain of atoms connected by springs (written down in one dimension, and easily generalized to three). Those are coupled oscillators; one diagonalizes them and finds the normal modes, each of which is a harmonic oscillator. Solving the field equation by a Fourier transform is just this diagonalization of the couplings between the springs. From the point of view of a field theory alone it is surprising: before carrying out the quantization, it is hard to anticipate that a quantized field is a collection of harmonic oscillators without the intuition from the discrete system.

From the questions:

- In the chain picture there is one oscillator at each point of space, and they are connected with each other in space.
- $`a_{\vec{k}}`$ is a constant operator here, an integration constant of the operator equation; that is why it carries no time dependence, unlike the $`\hat{a} ( t )`$ of problem set 1.
- There is an analog of coherent states for these oscillators.

<a id="s-4-3"></a>

## 4.3 Other Conserved Quantities

<sup>[▶ 18:48](https://www.youtube.com/watch?v=ryATZC_2ytw&t=1128s)</sup>

The Hamiltonian is one conserved quantity. There are others.

**Spatial translations** give momentum conservation. The Noether charge (found in the homework) is

<a id="eq-4.11"></a>

```math
P^{i} = - \int d^{3} \vec{x} \; \pi ( t , \vec{x} ) \, \partial_{i} \phi ( t , \vec{x} ) . \qquad \text{(4.11)}
```

There are two momenta here, which should not be confused. $`\pi`$ is the canonical momentum conjugate to the field variable $`\phi`$. $`P^{i}`$ is the **spacetime momentum**: the genuine physical momentum of the full system. Inserting the expressions for $`\pi`$ and $`\phi`$ again (a shorter calculation), one finds

<a id="eq-4.12"></a>

```math
P^{i} = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, k^{i} \, a_{\vec{k}}^{\dagger} a_{\vec{k}} . \qquad \text{(4.12)}
```

In this case there is no zero-point term. Again one sees explicitly that $`P^{i}`$ is time independent.

**Lorentz symmetry** leads to the conserved charges $`M^{\mu \nu}`$. In [problem set 2](41-problem-set-2.md) you find $`M^{\mu \nu}`$ in terms of $`\phi`$ and $`\pi`$; expressing it in terms of $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$ is a more tedious calculation and is left as the bonus problem there.

<a id="s-4-4"></a>

## 4.4 The Zero-Point Energy

<sup>[▶ 23:53](https://www.youtube.com/watch?v=ryATZC_2ytw&t=1433s)</sup>

The factor $`( 2 \pi )^{3} \delta_{( k )}^{( 3 )} ( 0 )`$ in [(4.10)](#eq-4.10) does not depend on $`\vec{k}`$, so it can be taken out of the integral:

<a id="eq-4.13"></a>

```math
E_{0} = ( 2 \pi )^{3} \delta_{( k )}^{( 3 )} ( 0 ) \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \frac{1}{2} \omega_{\vec{k}} . \qquad \text{(4.13)}
```

To understand the meaning of this term, recall the definition of the delta function as a Fourier transform,

<a id="eq-4.14"></a>

```math
( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} ) = \int d^{3} \vec{x} \; e^{i \vec{k} \cdot \vec{x}} . \qquad \text{(4.14)}
```

Setting $`\vec{k} = 0`$,

<a id="eq-4.15"></a>

```math
( 2 \pi )^{3} \delta_{( k )}^{( 3 )} ( 0 ) = \int d^{3} \vec{x} = V , \qquad \text{(4.15)}
```

the volume of the full space. To make sense of this quantity, imagine putting the whole universe in a big box; then $`V`$ is its total volume. With this interpretation,

<a id="eq-4.16"></a>

```math
E_{0} = V \varepsilon_{0} , \qquad \varepsilon_{0} = \frac{1}{2} \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} = \frac{1}{2} \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \sqrt{\vec{k}^{2} + m^{2}} , \qquad \text{(4.16)}
```

and $`\varepsilon_{0}`$ is the **energy density** of the zero-point energy.

**The integral is divergent.** There is a good physical reason. $`\varepsilon_{0}`$ is the energy in a unit volume. The field theory is the limit of a discrete system with lattice spacing $`a`$, with a harmonic oscillator at each lattice point, as $`a \to 0`$. In that limit any volume, however small, contains an infinite number of oscillators, and each contributes its zero-point energy. The divergence comes from the continuum of degrees of freedom.

This is the first divergent quantity we meet in quantum field theory, and it will not be the last: divergences are a fact of life here, because a field has a continuum of degrees of freedom. One of the key differences between quantum field theory and the quantum mechanics of a finite number of degrees of freedom lies in these divergences, and a big part of the subject is to understand how to treat them. They do not affect the physics, but treating them sometimes takes sophisticated tricks.

**The cosmological constant problem.** Whatever one does with an infinite quantity in the end (subtract it, ignore it, divide by it), one must first make it finite, just as one cuts off the series $`1 + \tfrac{1}{2} + \tfrac{1}{3} + \cdots`$ to estimate it. Here we impose a momentum cut-off,

<a id="eq-4.17"></a>

```math
| \vec{k} | < \Lambda , \qquad \text{(4.17)}
```

where $`\Lambda`$ corresponds to the scale at which this quantum field theory no longer applies; nothing says that it should apply at all length scales. In the lattice model, $`\Lambda`$ would be one over the lattice spacing. With the cut-off, $`\varepsilon_{0}`$ is finite but still a very big number. It cannot simply be ignored, since it is a physical zero-point energy that could in principle be measured. Quantum fields are around us all the time, but we do not see this large vacuum energy. This is the cosmological constant problem.

**From now on we ignore $`E_{0}`$** and write the Hamiltonian as the first term of [(4.9)](#eq-4.9) alone. Within the quantum field theory itself $`E_{0}`$ is an overall constant that does not do anything, like the constant one is free to add to a potential energy. Later we will see examples in which $`E_{0}`$ does have physical implications.

<a id="s-4-5"></a>

## 4.5 The Hilbert Space

<sup>[▶ 34:43](https://www.youtube.com/watch?v=ryATZC_2ytw&t=2083s)</sup>

**4.5.1 Vacuum and Excited States**

As for a harmonic oscillator, we first define the lowest energy state. The ground state, which we call the **vacuum** (there is nothing there) and denote by $`| 0 \rangle`$, is annihilated by all the $`a_{\vec{k}}`$:

<a id="eq-4.18"></a>

```math
a_{\vec{k}} | 0 \rangle = 0 \qquad \forall \, \vec{k} . \qquad \text{(4.18)}
```

General states are obtained as for a large number of harmonic oscillators: the oscillator $`\vec{k}_{1}`$ is excited $`n_{\vec{k}_{1}}`$ times, the oscillator $`\vec{k}_{2}`$ is excited $`n_{\vec{k}_{2}}`$ times, and so on,

<a id="eq-4.19"></a>

```math
| n_{\vec{k}_{1}} , n_{\vec{k}_{2}} , \ldots \rangle \propto \left( a_{\vec{k}_{1}}^{\dagger} \right)^{n_{\vec{k}_{1}}} \left( a_{\vec{k}_{2}}^{\dagger} \right)^{n_{\vec{k}_{2}}} \cdots | 0 \rangle . \qquad \text{(4.19)}
```

The simplest excited states are

<a id="eq-4.20"></a>

```math
a_{\vec{k}}^{\dagger} | 0 \rangle = | \vec{k} \rangle , \qquad a_{\vec{k}_{1}}^{\dagger} a_{\vec{k}_{2}}^{\dagger} | 0 \rangle = | \vec{k}_{1} , \vec{k}_{2} \rangle , \qquad \text{(4.20)}
```

where $`\vec{k}_{1}`$ and $`\vec{k}_{2}`$ may be the same. We are not yet careful about the normalization.

From the questions:

- That a state annihilated by every $`a_{\vec{k}}`$ exists is a postulate. But, just as for the ordinary harmonic oscillator, one can start from [(4.18)](#eq-4.18) and write down the wave function of the vacuum, here in terms of $`\phi`$.
- The notation in [(4.19)](#eq-4.19) suggests that only a countable number of the $`\vec{k}`$ are excited. It is only meant to say which oscillators are excited; the point is taken up in [Section 4.5.7](#s-4-5-7).

**4.5.2 Physical Interpretation: Particles**

<sup>[▶ 39:43](https://www.youtube.com/watch?v=ryATZC_2ytw&t=2383s)</sup>

What are the physical interpretations of these states? We look at their quantum numbers under the Hamiltonian and the spacetime momentum. For the vacuum (ignoring $`E_{0}`$),

<a id="eq-4.21"></a>

```math
H | 0 \rangle = 0 , \qquad P^{i} | 0 \rangle = 0 , \qquad \text{(4.21)}
```

since both operators have $`a_{\vec{k}}`$ on the right. For the state $`| \vec{k} \rangle`$,

<a id="eq-4.22"></a>

```math
H | \vec{k} \rangle = \omega_{\vec{k}} | \vec{k} \rangle , \qquad P^{i} | \vec{k} \rangle = k^{i} | \vec{k} \rangle . \qquad \text{(4.22)}
```

The first is obvious, because the oscillators are independent and we can use the result for one harmonic oscillator. The second is a one-step calculation with the usual commutator trick: acting with [(4.12)](#eq-4.12) on $`a_{\vec{k}}^{\dagger} | 0 \rangle`$, the commutator generates a delta function, which removes the integral and picks out the particular $`k^{i}`$,

<a id="eq-4.23"></a>

```math
P^{i} a_{\vec{k}}^{\dagger} | 0 \rangle = [ P^{i} , a_{\vec{k}}^{\dagger} ] | 0 \rangle = \int \frac{d^{3} \vec{k}'}{( 2 \pi )^{3}} \, k^{\prime i} \, a_{\vec{k}'}^{\dagger} [ a_{\vec{k}'} , a_{\vec{k}}^{\dagger} ] | 0 \rangle = k^{i} a_{\vec{k}}^{\dagger} | 0 \rangle . \qquad \text{(4.23)}
```

These equations have an obvious physical interpretation. The state $`| \vec{k} \rangle`$ has four-momentum

<a id="eq-4.24"></a>

```math
p^{\mu} = ( \omega_{\vec{k}} , \vec{k} ) , \qquad p^{2} = - m^{2} , \qquad \text{(4.24)}
```

which is exactly the momentum of an on-shell relativistic particle of mass $`m`$, since $`\omega_{\vec{k}} = \sqrt{\vec{k}^{2} + m^{2}}`$. It is therefore natural to interpret $`| \vec{k} \rangle`$ as **a particle of mass $`m`$**. (The mass is a parameter of the action [(4.1)](#eq-4.1); it is defined by the theory.)

For $`| \vec{k}_{1} , \vec{k}_{2} \rangle`$ the calculation is as simple. It is an eigenstate of $`H`$ and of $`P^{i}`$ with eigenvalues

<a id="eq-4.25"></a>

```math
E = \omega_{\vec{k}_{1}} + \omega_{\vec{k}_{2}} , \qquad \vec{k} = \vec{k}_{1} + \vec{k}_{2} . \qquad \text{(4.25)}
```

The most natural interpretation is **two particles**, of four-momenta $`( \omega_{\vec{k}_{1}} , \vec{k}_{1} )`$ and $`( \omega_{\vec{k}_{2}} , \vec{k}_{2} )`$.

The same holds for any state [(4.19)](#eq-4.19); they are all eigenvectors of $`H`$ and $`\vec{P}`$. The state $`| n_{\vec{k}_{1}} , n_{\vec{k}_{2}} , \ldots \rangle`$ corresponds to $`n_{\vec{k}_{1}}`$ on-shell particles of momentum $`\vec{k}_{1}`$, $`n_{\vec{k}_{2}}`$ particles of momentum $`\vec{k}_{2}`$, and so on.

(For each $`\vec{k}`$ the energy levels are uniformly spaced; the spectrum of the whole system, with all $`\vec{k}`$ together, is of course complicated.)

**4.5.3 Remarks**

<sup>[▶ 47:41](https://www.youtube.com/watch?v=ryATZC_2ytw&t=2861s)</sup>

0. **The theory can describe any number of particles.** Mathematically, our description is in terms of harmonic oscillators; but each excitation of an oscillator corresponds, from the spacetime point of view, to a particle. This is the beautiful thing about this theory.

1. **The particles are bosons.** Since $`[ a_{\vec{k}_{1}}^{\dagger} , a_{\vec{k}_{2}}^{\dagger} ] = 0`$ for any $`\vec{k}_{1}`$, $`\vec{k}_{2}`$, the creation operators can be commuted freely when a state is constructed. A general state therefore has full symmetry under permutations of the particles.

2. **All particles have positive energies.** The relation $`E^{2} = \vec{k}^{2} + m^{2}`$ has the two solutions $`E = \pm \omega_{\vec{k}}`$. But the eigenvalues of the physical states contain only $`+ \omega_{\vec{k}}`$: there is no negative-energy problem from taking the square root.

3. **The total energy of a state is the sum of the energies of all the particles.** So there are no interactions: a potential energy between particles would change the energy of two particles put together away from the sum of their individual energies. This is **a theory of free particles**. It is a good starting point: at least we now have particles.

From the questions:

- In this theory there is no way to change the momentum of a particle. Once created, it goes straight on; its momentum is conserved. Acting with $`a_{\vec{k}_{1}}^{\dagger}`$ again creates another particle of momentum $`\vec{k}_{1}`$. After the free theory we will consider the next simplest theory, which introduces interactions, and then the momentum of a particle can change.
- The particles described so far are localized in momentum and not at all in position: they are like the plane waves of non-relativistic quantum mechanics. States localized in space are wave packets, below. The commutation properties do not change, since everything is built from the $`a_{\vec{k}}^{\dagger}`$.

**4.5.4 Normalization**

<sup>[▶ 53:16](https://www.youtube.com/watch?v=ryATZC_2ytw&t=3196s)</sup>

So far we have not discussed the normalization of the states. For the single-particle states, the overlap reduces to the commutator of $`a_{\vec{k}}`$ and $`a_{\vec{k}'}^{\dagger}`$:

<a id="eq-4.26"></a>

```math
\langle \vec{k} | \vec{k}' \rangle = ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) . \qquad \text{(4.26)}
```

As you saw in [problem set 1](39-problem-set-1.md), the right-hand side is not a good object under Lorentz transformations. It can be transformed, but it does not transform nicely; then neither do the states $`| \vec{k} \rangle`$ themselves, which is inconvenient. We would like our states to have good properties under Lorentz transformations, so we choose a slightly different normalization and define (now without the vector sign in the ket)

<a id="eq-4.27"></a>

```math
| k \rangle = \sqrt{2 \omega_{\vec{k}}} \, | \vec{k} \rangle = \sqrt{2 \omega_{\vec{k}}} \, a_{\vec{k}}^{\dagger} | 0 \rangle , \qquad \text{(4.27)}
```

for which

<a id="eq-4.28"></a>

```math
\langle k | k' \rangle = 2 \omega_{\vec{k}} \, ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) . \qquad \text{(4.28)}
```

(One factor $`\sqrt{2 \omega}`$ comes from each state; because of the delta function, and since $`\omega_{\vec{k}}`$ depends only on the spatial momentum, the two are equal.) The combination $`\omega_{\vec{k}} \, \delta^{( 3 )} ( \vec{k} - \vec{k}' )`$ is the one you recognize from the problem set: it is Lorentz invariant. **This is the normalization we use from now on.**

With it one can show ([problem set 3](43-problem-set-3.md)) that

<a id="eq-4.29"></a>

```math
U_{\Lambda} | k \rangle = | \Lambda k \rangle , \qquad \text{(4.29)}
```

where $`\Lambda`$ is a Lorentz transformation, $`U_{\Lambda}`$ is the operator that generates it, and $`\Lambda k`$ is the Lorentz-transformed momentum. The states $`| \vec{k} \rangle`$ of [(4.20)](#eq-4.20) do not have this property.

**4.5.5 Wave Packets**

<sup>[▶ 59:13](https://www.youtube.com/watch?v=ryATZC_2ytw&t=3553s)</sup>

The state $`| k \rangle`$ is a momentum eigenstate, like a plane wave. A general single-particle state is a superposition,

<a id="eq-4.30"></a>

```math
| \psi \rangle = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, f ( \vec{k} ) \, | k \rangle , \qquad \text{(4.30)}
```

with an arbitrary function $`f ( \vec{k} )`$. The integral is over the spatial momentum only, since only its components are independent. Any single-particle state can be written this way. In particular, one can choose $`f ( \vec{k} )`$ to construct a wave packet localized in space (there are exercises on this in [problem set 3](43-problem-set-3.md)).

One could have objected earlier to calling $`| \vec{k}_{1} , \vec{k}_{2} \rangle`$ a two-particle state: each factor is a plane wave, which covers all of space, so in what sense are there two particles? Using

<a id="eq-4.31"></a>

```math
\int \frac{d^{3} \vec{k}_{1}}{( 2 \pi )^{3}} \frac{d^{3} \vec{k}_{2}}{( 2 \pi )^{3}} \, f ( \vec{k}_{1} , \vec{k}_{2} ) \, | k_{1} , k_{2} \rangle \qquad \text{(4.31)}
```

with an appropriate function $`f ( \vec{k}_{1} , \vec{k}_{2} )`$, one can construct two widely separated wave packets in space. These are genuine two-particle states, which confirms that $`| k_{1} , k_{2} \rangle`$ should be interpreted as the plane-wave version of a two-particle state.

From the questions: there is no position operator any more ($`\vec{x}`$ is a label of the field), so what is conjugate to the momentum operator? In non-relativistic quantum mechanics there is a state localized at a point, with wave function $`\delta ( \vec{x} - \vec{x}_{0} )`$. In the relativistic theory there is no analog of such a state, precisely because there is no position operator. A problem of [problem set 3](43-problem-set-3.md) explores this; with the formalism developed so far you already have the power to examine such questions yourself.

**4.5.6 Structure of the Hilbert Space**

<sup>[▶ 1:04:40](https://www.youtube.com/watch?v=ryATZC_2ytw&t=3880s)</sup>

Because there is no interaction, the structure of the Hilbert space is special. The full Hilbert space $`\mathscr{H}`$ separates into the vacuum, the one-particle Hilbert space $`\mathscr{H}_{1}`$, the two-particle Hilbert space $`\mathscr{H}_{2}`$, and so on,

<a id="eq-4.32"></a>

```math
\mathscr{H} = | 0 \rangle \oplus \mathscr{H}_{1} \oplus \mathscr{H}_{2} \oplus \cdots , \qquad \text{(4.32)}
```

and these have nothing to do with each other. The set of states with a finite number of particles is called a **Fock space**. The number of particles in a state of the Fock space can be as large as one wants (ten billion, a hundred billion) but it is finite.

<a id="s-4-5-7"></a>

**4.5.7 Normalizable States**

<sup>[▶ 1:05:29](https://www.youtube.com/watch?v=ryATZC_2ytw&t=3929s)</sup>

The states $`| \vec{k} \rangle`$, $`| k \rangle`$, $`| k_{1} , k_{2} \rangle`$ are normalized to delta functions. Strictly speaking they are not normalizable, just as

<a id="eq-4.33"></a>

```math
\psi = e^{i k x} \qquad \text{(4.33)}
```

is not normalizable in non-relativistic quantum mechanics. They are convenient for various mathematical operations, but they are not genuine physical states and are not in the physical Hilbert space. A physical state is, for example, a state [(4.30)](#eq-4.30) with $`f ( \vec{k} )`$ chosen so that it is normalizable:

<a id="eq-4.34"></a>

```math
\langle \psi | \psi \rangle = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, | f ( \vec{k} ) |^{2} < \infty . \qquad \text{(4.34)}
```

> [!NOTE]
> **Note by Claude.** [(4.34)](#eq-4.34) is as on the board. With the states $`| k \rangle`$ of [(4.27)](#eq-4.27) and their normalization [(4.28)](#eq-4.28), the integrand of $`\langle \psi | \psi \rangle`$ is $`2 \omega_{\vec{k}} \, | f ( \vec{k} ) |^{2}`$; without the factor $`2 \omega_{\vec{k}}`$ it is the norm of $`\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} f ( \vec{k} ) | \vec{k} \rangle`$. The statement that $`f`$ must be square-integrable in this sense is not affected.

For this reason one sometimes (not very often) chooses a basis of functions $`\{ f_{i} \}`$, with $`i`$ running over some set of numbers, and defines

<a id="eq-4.35"></a>

```math
| \alpha_{i} \rangle = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, f_{i} ( \vec{k} ) \, | k \rangle . \qquad \text{(4.35)}
```

The $`| \alpha_{i} \rangle`$ provide a basis of normalizable single-particle states.

A fun mathematical fact, related to the earlier question: naively the $`| k \rangle`$ form an uncountable, continuous basis of the single-particle states. But once normalizability is imposed, $`f`$ must be normalizable, and one can show that a basis of the normalizable $`f`$ is countable. So the one-particle Hilbert space is generated by a countable basis, just as in ordinary quantum mechanics.

<a id="s-4-6"></a>

## 4.6 The Role of Noether Charges

<sup>[▶ 1:11:09](https://www.youtube.com/watch?v=ryATZC_2ytw&t=4269s)</sup>

**Classically**, suppose the action is invariant under continuous transformations of the infinitesimal form

<a id="eq-4.36"></a>

```math
\phi_{a} \to \phi_{a}' = \phi_{a} + \epsilon_{\alpha} f_{a}^{\alpha} ( \phi_{a} ) , \qquad \text{(4.36)}
```

where the $`\epsilon_{\alpha}`$ are infinitesimal parameters, $`\alpha = 1 , 2 , \ldots`$ labels the different symmetries, and $`a`$ labels the different fields. Then for each symmetry there is a conserved current,

<a id="eq-4.37"></a>

```math
J_{\alpha}^{\mu} , \qquad \partial_{\mu} J_{\alpha}^{\mu} = 0 . \qquad \text{(4.37)}
```

The general formula for the Noether current that we derived is, with the index $`\alpha`$ added to allow for more than one symmetry,

<a id="eq-4.38"></a>

```math
J_{\alpha}^{\mu} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} f_{a}^{\alpha} - K_{\alpha}^{\mu} , \qquad \text{(4.38)}
```

where $`K_{\alpha}^{\mu}`$ is the total derivative by which the Lagrangian density changes under the transformation,

<a id="eq-4.39"></a>

```math
\delta \mathcal{L} = \epsilon_{\alpha} \, \partial_{\mu} K_{\alpha}^{\mu} . \qquad \text{(4.39)}
```

The conserved charge of each current is the integral of its zeroth component,

<a id="eq-4.40"></a>

```math
Q_{\alpha} = \int d^{3} \vec{x} \; J_{\alpha}^{0} . \qquad \text{(4.40)}
```

**At the quantum level**, two properties are important.

First, as we have already seen for the Hamiltonian and the momentum operator, $`Q_{\alpha}`$ is time independent: it is a constant operator. This is the statement that it is conserved.

Second, the commutator of $`Q_{\alpha}`$ with the fields generates the transformation:

<a id="eq-4.41"></a>

```math
[ \epsilon_{\alpha} Q_{\alpha} , \phi_{a} ] = - i \epsilon_{\alpha} f_{a}^{\alpha} . \qquad \text{(4.41)}
```

(For $`Q`$ it does not matter whether the index $`\alpha`$ is written upstairs or downstairs.) This can be shown explicitly, starting from the zeroth component of the current [(4.38)](#eq-4.38), whose first term is

<a id="eq-4.42"></a>

```math
\frac{\partial \mathcal{L}}{\partial ( \partial_{0} \phi_{a} )} f_{a}^{\alpha} . \qquad \text{(4.42)}
```

We ran out of time here; the derivation is left for the next lecture.

So at the quantum level the charge generates the infinitesimal transformation. One can also exponentiate a conserved charge $`Q`$,

<a id="eq-4.43"></a>

```math
U_{\lambda} = e^{i \lambda Q} , \qquad \text{(4.43)}
```

and this operator, acting on the fields, generates the **finite** transformations:

<a id="eq-4.44"></a>

```math
U_{\lambda} \, \phi_{a} \, U_{\lambda}^{\dagger} = \phi_{a}' . \qquad \text{(4.44)}
```

In [problem set 2](41-problem-set-2.md) you check a couple of simple examples yourself and will see that this works. In the next lecture we give a simple derivation showing that it works in general.

---

[← Lecture 3 Notes](06a-lecture-3-notes.md) · [Contents](00-contents.md) · [Lecture 4: transcript](07-lecture-4-canonical-quantization-of-a-free-scalar-field-theory.md) · [Lecture 5 Notes →](08a-lecture-5-notes.md)
