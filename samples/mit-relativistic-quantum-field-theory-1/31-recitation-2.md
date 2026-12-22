[← Recitation 1](30-recitation-1.md) · [Contents](00-contents.md) · [Recitation 3 →](32-recitation-3.md)

---

# Recitation 2

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec02.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-2"></a>Recitation 2

**Wentao Cui**

**February 17, 2023**

</div>

## <a id="s-1-quantization-in-quantum-mechanics"></a>1 Quantization in Quantum Mechanics

<a id="01-1-1-first-there-was-hamilton"></a>

## 1.1 First, there was Hamilton

Let us review classical mechanics, in the Hamiltonian formalism:

```math
\begin{array}{ll}
\bullet & \text{ States } : \text{ given } \text{ by } a \text{ point } \text{ in } \text{ phase } \text{ space } M = \mathbb{R}^{2 d} \text{ with } \text{ coordinates } ( q_{j} ,p_{j} ) \text{ for } 1 \leq j \leq d \\ 
\bullet & \text{ Observables } : \text{ functions } \text{ on } \text{ phase } \text{ space } , F ( M ) \\ 
\bullet & \text{ Dynamics } : \text{ states } \text{ evolve } \text{ according } \text{ to } \text{ Hamilton } ’ s \text{ equations } , \dot{q}_{j} = \tfrac{\partial H}{\partial p_{j}} , \dot{p}_{j} = - \tfrac{\partial H}{\partial q_{j}} \\ 
\end{array}
```

We can capture the dynamics by defning the Poisson bracket

```math
\{\cdot , \cdot \} : F ( M ) \times F ( M ) \to F ( M ) , \quad ( f_{1} ,f_{2} ) \mapsto \{ f_{1} ,f_{2} \} = \frac{\partial f_{1}}{\partial q_{i}} \frac{\partial f_{2}}{\partial p_{i}} - \frac{\partial f_{1}}{\partial p_{i}} \frac{\partial f_{2}}{\partial q_{i}}
```

- Mathematically, it gives $`F ( M )`$ a group structure (more precisely, a Lie algebra structure, due to antisymmetry + Jacobi identity)

- The Poisson bracket generates time translations: an observable evolves in time

  ```math
  \frac{dA}{dt} = \frac{\partial A}{\partial q_{i}} \dot{q}_{i} + \frac{\partial A}{\partial p_{i}} \dot{p}_{i} + \frac{\partial A}{\partial t} = \{ A, H \} + \frac{\partial A}{\partial t}
  ```

  where the second term vanishes if $`A`$ does not explicitly depend on time

- Observe: this looks a lot like the equations of motion for operators in the Heisenberg picture

  ```math
  \frac{d \mathcal{O}}{dt} = - i [ \mathcal{O} ,H ] + \frac{\partial \mathcal{O}}{\partial t}
  ```

<a id="02-1-2-quantization"></a>

## 1.2 Quantization

<a id="quantization"></a>Quantization: the procedure of turning a classical theory into a valid quantum theory

- Many quantization schemes in QM: Dirac quantization, path-integral quantization, deformation quantization, geometric quantization, etc. Can generalize each of these to QFT.

<a id="axiom"></a>Axiom: whenever a group $`G`$ acts on a classical system, in the corresponding quantum theory, the Hilbert space $`\mathcal{H}`$ carries a unitary representation of $`G`$ (have ‘operators’)

<a id="dirac-quantization"></a>Dirac quantization: promote each classical observable $`f`$ to an self-adjoint operator $`\hat{O}_{f}`$ acting on a Hilbert space $`\mathcal{H}`$ such that $`\hat{O}_{\{ f,g \}} = - \tfrac{i}{\hbar} [ \hat{O}_{f} , \hat{O}_{g} ]`$ (replace P.B. with commutators)

- If we view $`F ( M )`$ as a group with operation given by the Poisson bracket, quantization gives a unitary representation on $`\mathcal{H}`$

- For positions and momenta, we have:

  ```math
  [ \hat{q}_{i} , \hat{q}_{j} ] = [ \hat{p}_{i} , \hat{p}_{j} ] = 0 , \quad [ \hat{q}_{i} , \hat{p}_{j} ] = i \hbar
  ```

  <div align="right"><a href="pdf/mit8_323_s23_rec02.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
  <hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
  <a id="02-1-2-quantization--p2" href="pdf/mit8_323_s23_rec02.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

  We can try continue this prescription to more complicated functions of $`q`$ and $`p`$, but this breaks down for polynomials of degree $`\geq 3`$ (Groenewold’s theorem). In particular, operator ordering ambiguities generate corrections of higher-order in $`h`$. To second order in $`q`$ and $`p`$ said ordering ambiguities are not fatal, making quantities like the Hamiltonian well-defned.

Usually, we only care about restricting quantization to linear (sometimes quadratic) polynomials in $`x , p`$

- In classical mechanics, linear functions in $`q`$ and $`p`$ are closed under taking Poisson brackets, generating the Heisenberg group

- In quantum mechanics, we want operators satisfying (taking $`\hbar = 1`$)

  ```math
  [ \hat{q}_{i} , \hat{q}_{j} ] = [ \hat{p}_{i} , \hat{p}_{j} ] = 0 , \quad [ \hat{q}_{i} , \hat{p}_{j} ] = i
  ```

  Existence and uniqueness: given by the Stone-von Neumann theorem

<a id="the-stone-von-neumann-theorem"></a>The Stone-von Neumann theorem:

1. There are no fnite dimensional representations of the Heisenberg group

I.e. $`\hat{x}`$ and $`\hat{p}`$ cannot be fnite dimensional matrices (proof: take trace) 2. All (irreducible) representations of $`\hat{x}`$ and $`\hat{p}`$ are unitarily equivalent, and act on the Hilbert space of

square-integrable functions $`L^{2} ( \mathbb{R} )`$

This is the most important theorem in quantum mechanics. In particular (2) proves that the following are all equivalent.

- <a id="position-space-representation"></a>Position-space representation: $`\hat{x} \to x , \quad \hat{p} = - i \tfrac{\partial}{\partial x}`$

- <a id="momentum-space-representation"></a>Momentum-space representation: $`\hat{x} \to i \tfrac{\partial}{\partial x}`$ , $`\hat{p} = p`$ related by Fourier (unitary!)

- We have a representation at every $`t`$. Time evolution, then, relates representations at diferent times, $`( \hat{x} ( t ) , \hat{p} ( t ) , \mathcal{H} ( t ) ) .`$ By Stone-von Neumann all representations of $`\hat{x}`$ and $`\hat{p}`$ are unitarily equivalent, so time-evolution must be unitary. There is an inherent ambiguity: we can either evolve the operators (active), the states (passive), or something in-between, but all these are fundamentally the same. This demonstrates the equivalence of the Heisenberg and Schrödinger pictures of QM.

In practice, to quantize a Lagrangian system we do the following.

1. Identify the generalized coordinates (degrees of freedom) $`q_{i}`$ of a classical system<br>
2. Derive the conjugate generalized momenta $`p_{i}`$ from the Lagrangian.

3. Promote $`( q_{i} ,p_{i} )`$ into operators $`( \hat{q}_{i} , \hat{p}_{i} )`$, which satisfy the canonical commutation relations

```math
[ \hat{q}_{i} , \hat{p}_{j} ] = i \hbar \{ q_{i} ,p_{j} \} = i \hbar \delta_{ij}
```

<a id="example"></a>Example: the classical harmonic oscillator, $`L = \tfrac{1}{2} \dot{x}`$<sup>2</sup> $`- \tfrac{1}{2} \omega^{2 2} x`$ (e.o.m. $`\ddot{x} - \omega^{2} x = 0`$)

- <a id="conjugate-momentum"></a>Conjugate momentum: $`p = \dot{x}`$ , Hamiltonian $`H = \tfrac{1}{2} p^{2} + \tfrac{1}{2} \omega^{2} x^{2}`$

- We can introduce ‘normal coordinates’ $`a = \tfrac{1}{\sqrt{2 \omega}} ( \omega x + ip ) , \quad a^{*} = \tfrac{1}{\sqrt{2 \omega}} ( \omega x - ip ) , \quad H = \omega aa^{*}`$

- <a id="quantization-2"></a>Quantization: can promote $`( x, p )`$ to operators, or $`( a, a^{*} )`$ to operators. Suppose we do the latter. the commutator is given by the Poisson bracket

  ```math
  [ \hat{a} , \hat{a}^{*} ] = i \hbar \{ a, a^{*} \} = i \hbar \left( \frac{\partial a}{\partial x} \frac{\partial a^{*}}{\partial p} - \frac{\partial a}{\partial p} \frac{\partial a^{*}}{\partial x} \right) = i \hbar ( - i ) = 1
  ```

- The operators $`\hat{a} , \hat{a}^{\dagger}`$ naturally act on the Bargmann-Fock space of square-integrable holomorphic (complex diferentiable) functions. By Stone-von Neumann, there must be a unitary map between this and $`L^{2} ( \mathbb{R} )`$ in the position representation. Indeed there is, you should think of this map as just a change of basis. This map identifes Bargmann-Fock as the space of coherent states. Mathematically, it’s nice to work in the basis of coherent states, because unlike with delta-functions and plane waves, I never encounter any problems with infnities or normalizability.

<a id="03-2-1-classical-field-theory"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="03-2-1-classical-field-theory--p2" href="pdf/mit8_323_s23_rec02.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

## 2.1 Classical Field Theory

We review some basic feld theory. We work in Minkowski space, with a scalar feld $`\phi`$. Everything in this discussion can be extended to vector, tensor, and spinor felds with some efort (sometimes, with a lot of efort), which will be the subject of much of this course.

The starting point is the action. This is the time-integral of the Lagrangian $`L`$, or the spacetime-integral of the Lagrangian density $`\mathcal{L}`$.

```math
S [ \phi ] = \int dtL [ \phi ] = \int d^{4} x \mathcal{L} ( \phi , \partial_{\mu} \phi )
```

What it means for $`\phi`$ to be a Lorentz scalar is that under a Lorentz transformation $`\Lambda`$, the feld transforms as $`\phi \to \phi^{\prime}`$, such that $`\phi^{\prime} ( \Lambda x ) = \phi ( x )`$. This is a confusing point, so I’ll elaborate. [draw picture]

The principle of least action leads to the Euler-Lagrange equations of motion, which governs the time-evolution of $`\phi`$.

```math
\partial_{\mu} \left( \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi )} \right) = \frac{\partial \mathcal{L}}{\partial \phi}
```

Symmetries and Noether’s theorem. Ask class if they want to go over an example. Use 2-component scalar feld $`\phi_{a}`$ with SO(2) symmetry. Angular momentum.

To prepare for quantization, let us pick a specifc model. Namely, we work with a free (zero potential) real scalar feld of mass $`m`$, with Lagrangian and equation of motion given by

```math
\mathcal{L} = - \frac{1}{2} ( \partial \phi )^{2} - m^{2} \phi^{2} , \quad ( \partial^{2} - m^{2} ) \phi ( x ) = 0
```

The conjugate momentum to $`\phi`$ is $`\pi = \partial_{t} \phi = \dot{\phi}`$. The Hamiltonian density is thus

```math
\mathcal{H} = \frac{1}{2} \pi^{2} + \frac{1}{2} ( \nabla \phi )^{2} + \frac{1}{2} m^{2} \phi^{2}
```

In order to determine the degrees of freedom of our system, let us examine the equations of motion, which we write in Fourier (momentum) space $`\tilde{\phi} ( t, \mathbf{k} )`$:

```math
( - \partial_{t}^{2} + \omega_{\mathbf{k}}^{2} ) \tilde{\phi} ( t, \mathbf{k} ) = 0
```

Here $`\omega_{\mathbf{k}}^{2} = \mathbf{k}`$<sup>2</sup> $`+ m^{2}`$, and $`\mathbf{k}`$ a free parameter. The equation of motion for our feld has now been decoupled into its momentum components. For each $`\mathbf{k} \in \mathbb{R}^{3}`$ we have such an equation, which is precisely the equation of motion for a harmonic oscillator of frequency $`\omega_{\mathbf{k}}`$. The moral is that now we can immediately read of our system’s degrees of freedom: for each (continuous) momentum value we get a harmonic oscillator. This is a generic feature of free QFTs.

<a id="04-2-2-canonical-quantization"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/mit8_323_s23_rec02.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a> <sup>Quantization in QFT</sup>

## 2.2 Canonical Quantization

We are ready to quantize our theory, and in fact we can immediately quote our results from earlier for a single harmonic oscillator. The mode $`\tilde{\phi} ( t, \mathbf{k} )`$ becomes an operator $`\tilde{\hat{\phi}} ( t, \mathbf{k} )`$ given by

```math
\hat{\tilde{\phi}}(t, \mathbf{k}) = \frac{1}{\sqrt{2\omega_{\mathbf{k}}}} (\hat{a}_{\mathbf{k}}(t) + \hat{a}_{\mathbf{k}}^{\dagger}(t)) = \frac{1}{\sqrt{2\omega_{\mathbf{k}}}} (\hat{a}_{\mathbf{k}}e^{-i\omega_{\mathbf{k}}t} + \hat{a}_{\mathbf{k}}^{\dagger}e^{i\omega_{\mathbf{k}}t})
```

```math
3
```

<div align="right"><a href="pdf/mit8_323_s23_rec02.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_rec02.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

To get back to position space we take a Fourier transform to yield a mode expansion:

```math
\hat{\phi} ( t, \mathbf{x} ) = \int \frac{d^{3} \mathbf{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} ( \hat{a}_{\mathbf{k}} e^{- i\omega_{\mathbf{k}} t + i \mathbf{k} \cdot \mathbf{x}} + \hat{a}_{\mathbf{k}}^{\dagger} e^{i\omega_{\mathbf{k}} t - i \mathbf{k} \cdot \mathbf{x}} )
```

This is an important equation in QFT. We can also compute the canonical momentum:

```math
\hat{\pi} ( t, \mathbf{x} ) = \partial_{t} \hat{\phi} ( t, \mathbf{x} ) = - i \int \frac{d^{3} \mathbf{k}}{( 2 \pi )^{3}} \sqrt{\frac{\omega_{\mathbf{k}}}{2}} ( \hat{a}_{\mathbf{k}} e^{- i\omega_{\mathbf{k}} t + i \mathbf{k} \cdot \mathbf{x}} - \hat{a}_{\mathbf{k}}^{\dagger} e^{i\omega_{\mathbf{k}} t - i \mathbf{k} \cdot \mathbf{x}} )
```

Finally, quantization. There are two ways we can do this.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Demanding the canonical commutation relations for a generalized coordinate and conjugate momenta, in this case the pair $`\phi`$ and $`\pi`$:

<!-- pdf2md:fix [ \hat{\phi} ( t, \mathbf{x} ) ,\phi ˆ ( t, \mathbf{x}^{\prime} ) ] = [ \hat{\pi} ( t, \mathbf{x} ) ,\pi ˆ ( t, \mathbf{x}^{\prime} ) ] = 0 , \quad [ \hat{\phi} ( t, \mathbf{x} ) ,\pi ˆ ( t, \mathbf{x}^{\prime} ) ] = i\delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} ) -->

```math
[ \hat{\phi} ( t, \mathbf{x} ) ,\hat{\phi} ( t, \mathbf{x}^{\prime} ) ] = [ \hat{\pi} ( t, \mathbf{x} ) ,\hat{\pi} ( t, \mathbf{x}^{\prime} ) ] = 0 , \quad [ \hat{\phi} ( t, \mathbf{x} ) ,\hat{\pi} ( t, \mathbf{x}^{\prime} ) ] = i\delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} )
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** Three of the hats had come out behind their letters.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Using the above insight where we have a continuum of harmonic oscillators we want to quantize:

```math
[ \hat{a}_{\mathbf{k}} , \hat{a}_{\mathbf{k}^{\prime}} ] = [ \hat{a}_{\mathbf{k}}^{\dagger} , \hat{a}_{\mathbf{k}^{\prime}}^{\dagger} ] = 0 , \quad [ \hat{a}_{\mathbf{k}} , \hat{a}_{\mathbf{k}^{\prime}}^{\dagger} ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )
```

The prefactor $`( 2 \pi )^{3}`$ is not important, since it can always be removed by rescaling operators. However, it is necessary so that (1) and (2) are consistent, as one can check using the mode expansions for $`\hat{\phi} ( x^{\mu} )`$ and $`\hat{\pi} ( x^{\mu} )`$. In fact, (1) and (2) are equivalent in that imposing each commutator implies the other, serving as a good consistency check of our theory.

</div>

By imposing the necessary canonical commutation relations, we have thus quantized a classical feld theory, paving the way for quantum feld theory.

It remains to discuss the Hilbert space of our theory, and again we draw from our knowledge of the quantum harmonic oscillator. $`\mathcal{H}`$ is generated by acting creation operators $`\hat{a}_{\mathbf{k}}`$ on some vacuum state $`| 0 \rangle`$. There is an important diference: in QM creation operators create one unit of energy quanta. In QFT, a creation operator $`\hat{a}_{\mathbf{k}}^{\dagger}`$ creates a bona fde particle of momentum $`\mathbf{k}`$. The total Hilbert space is thus

```math
\mathcal{H} = \bigoplus_{n \geq 0} \mathcal{H}_{n} , \quad \mathcal{H}_{n} = \text{ span } \{ \hat{a}_{\mathbf{k}_{1}}^{\dagger} \cdots \hat{a}_{\mathbf{k}_{n}}^{\dagger} | 0 \rangle \}
```

where $`\mathcal{H}_{n}`$ is the $`n`$-particle sector, and $`| 0 \rangle`$ is the vacuum state (Note that $`\mathcal{H}_{0} = \{| 0 \rangle \}`$). When we do quantum mechanics without QFT, we are locked into working in a particular sector $`\mathcal{H}_{n}`$. On the other hand, QFT provides a natural way to move between sectors: particle creation and annihilation are intrinsic to the theory.

A last note. In quantum mechanics, we have position operators $`\hat{x}`$, but no time operator $`t`$. In quantum mechanics time serves a privileged role as a parameter. Special relativity tells us that space and time are intimately related, and so in QFT we demote position to the same status as time, from an operator to just a parameter. Indeed, felds take values in both position and time. There is another way to approach particle physics. Namely, we could have also promoted time to an operator and retain position operators so they are again on equal footing. Doing so, one encounters several problems. For instance, owing to the $`- 1`$ in the Minkowski metric, the Hilbert space no longer has a positive defnite inner product. This is very bad, but not fatal–the theory can be remedied by restricting to a ‘physical’ Hilbert space. One can proceed to get a consistent quantum theory, but this is hard, less intuitive, and not particularly insightful for us. However, the approach of promoting time to an operator is how string theory is formulated, at least perturbatively.

<div align="right"><a href="pdf/mit8_323_s23_rec02.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_rec02.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a> <sup>2.3 The Role of Time in Quantization</sup>

I just told you that time and space should be treated equally, since they are part of the same entity we

```math
\begin{array}{ll}
\text{call} & \text{spacetime. I will proceed to tell you why the opposite is true: even in QFT, time has a very privileged} \\ 
\text{role} & \text{to play.} \\ 
\text{Let} & \text{us return to our scalar equation of motion,} \\ 
\end{array}
```

```math
( - \partial_{t}^{2} + \omega_{\mathbf{k}}^{2} ) \tilde{\phi} ( t, \mathbf{k} ) = 0
```

This is a second order ODE, so for a given $`\omega_{\mathbf{k}}`$ this has 2 solutions: $`\tilde{\phi} ( t, \mathbf{k} ) \propto e^{\pm i\omega_{\mathbf{k}} t}`$. One has positive frequency, and the other negative frequencies: it is this which demarcates particles from antiparticles. To be more precise, it is this $`\partial_{t}`$ operator whose eigenvalues separates modes into positive and negative frequency. In the language of general relativity, this separation depends on the existence of a global timelike Killing vector, which is a coordinate transformation which preserves the metric. In special relativity we work in Minkowski space, where $`\partial_{t}`$ fulflls this role.

More generally, we can quantize a feld theory in curved spacetimes that lack a timelike Killing vector. There is thus no natural decomposition of $`\phi`$ into positive and negative frequencies, into particles and antiparticles, into creation and annihilation operators. In fact, the notion of a particle in curved space does not have universal signifcance, and is observer-dependent. A state where one observer observes no particles, another observer might see them. Because the creation and annihilation operators are crucial to defning the vacuum of the theory, diferent observers will have diferent vacua. Generically, such vacua are no longer devoid of particles, even if an observer is free-falling. In Minkowski space we don’t have this problem because the vacuum state we defned earlier today is the agreed vacuum for all inertial observers, as both are invariant under the Poincaré group.

Let me end of today with 2 experimental consequences of formulating QFT in curved space.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Consider 2 observers in Minkowski space, with a scalar feld. The frst is inertial, and the second is uniformly accelerating at $`a`$. Suppose the feld is in the vacuum state for the inertial observer, which is just the $`| 0 \rangle`$ state we wrote above. Then, the accelerating observer will see a thermal bath of particles, at temperature $`T \propto a`$. This phenomenon is called Unruh radiation, with $`T`$ the Unruh temperature.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Consider a scalar feld in a universe that is asymptotically Minkowski at early and late times, but undergoes a period of infation from $`t_{1}`$ to $`t_{2}`$. Then, even if the feld $`\phi`$ is prepared in the vacuum state at time $`t = -\infty`$, an inertial observer at late times will see particles: this is the phenomenon of particle creation is cosmological spacetimes.

</div>


---

[← Recitation 1](30-recitation-1.md) · [Contents](00-contents.md) · [Recitation 3 →](32-recitation-3.md)
