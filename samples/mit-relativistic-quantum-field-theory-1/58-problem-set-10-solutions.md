[← Problem Set 10](57-problem-set-10.md) · [Contents](00-contents.md) · [Problem Set 11 →](59-problem-set-11.md)

---

# Problem Set 10 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_10sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-10-solutions"></a>8.323 Problem Set 10 Solutions

**April 25, 2023**

</div>

## <a id="s-question-1-chiral-symmetry-15-points"></a>Question 1: Chiral Symmetry (15 points)

Consider the Dirac action with $`m = 0`$. (a) Show that the action is invariant under transformations

```math
\psi \to e^{i\alpha \gamma^{5}} \psi
```

The Dirac conjugate transforms as:

```math
\bar{\psi}^{\prime} = \psi^{\dagger} e^{- i\alpha \gamma^{5}} \gamma^{0} = \psi^{\dagger} \gamma^{0} e^{i\alpha \gamma_{5}} = \bar{\psi} e^{i\alpha \gamma_{5}}
```

where we use that $`\{ \gamma_{5} ,\gamma^{\mu} \} = 0`$. The second equality can be made more epxlicit by expanding the exponential, anticommuting the $`\gamma^{0}`$ through each term, and resummiong. Therefore, the massless Dirac Lagrangian transforms as

<!-- pdf2md:fix \mathcal{L}^{\prime} = - i \bar{\psi}^{\prime} {\partial\!\!\!/} \psi^{\prime} = - i \bar{\psi} e^{i\alpha \gamma_{5}} \gamma^{\mu} e^{i\alpha \gamma^{5}} \psi \partial_{\mu} \psi = - i \bar{\psi} \gamma^{\mu} e^{- i\alpha \gamma_{5}} e^{i\alpha \gamma^{5}} \psi \partial_{\mu} \psi = - i \bar{\psi} {\partial\!\!\!/} \psi = \mathcal{L} -->

```math
\mathcal{L}^{\prime} = - i \bar{\psi}^{\prime} {\partial\!\!\!/} \psi^{\prime} = - i \bar{\psi} e^{i\alpha \gamma_{5}} \gamma^{\mu} e^{i\alpha \gamma^{5}} \psi \partial_{\mu} \psi = - i \bar{\psi} \gamma^{\mu} e^{- i\alpha \gamma_{5}} e^{i\alpha \gamma^{5}} \psi \partial_{\mu} \psi = - i \bar{\psi} {\partial\!\!\!/} \psi = \mathcal{L}
```

Therefore, the action is invariant.

(b) Construct the Noether current for the above symmetry.

Under an infinitesmial chiral rotation, $`\delta \psi = i\alpha \gamma^{5} \psi`$. Noting from (a) that the Lagrangian is invariant, the Noether current is thus:

```math
j_{5}^{\mu} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \psi )} \delta \psi = \bar{\psi} \gamma^{\mu} \gamma^{5} \psi
```

(c) Find how the mass termThe mass term transforms as:$`m \bar{\psi} \psi`$ transforms. Is it invariant?

```math
m \bar{\psi} \psi \to m \bar{\psi}^{\prime} \psi^{\prime} = m \bar{\psi} e^{i\alpha \gamma_{5}} e^{i\alpha \gamma_{5}} \psi = e^{2 i\alpha \gamma_{5}} m \bar{\psi} \psi
```

Since $`\alpha`$ is arbitrary, this is not left invariant under the chiral rotation.

<div align="right"><a href="pdf/mit8_323_s23_pset_10sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_10sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

## <a id="s-question-2-quantizingf-the-theory-of-majorana-fermions-25-points"></a>Question 2: Quantizingf the Theory of Majorana Fermions (25 points)

Consider the theory of Majorana fermions discussed in Problem Set 9, written in terms of a 2-component complex spinor $`\psi_{L}`$

```math
\mathcal{L}_{L} = i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} - \frac{m}{2} ( \psi_{L}^{T} \sigma^{2} \psi_{L} + \psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} )
```

where $`\psi^{T}`$ denotes the transpose of $`\psi`$, and $`\sigma^{\mu} = ( 1 , \vec{\sigma} )`$.

(a) Write down the equal time canonical quantization relations.

For the Majorana Lagrangian above, the conjugate momentum to $`\psi_{L}`$ is

```math
\pi_{L} = i\psi_{L}^{\dagger}
```

Therefore, the canonical anticommutation relations are

```math
\{ \psi_{La} ( t, \mathbf{x} ) ,\psi_{Lb} ( t, \mathbf{x}^{\prime} ) \} = \{ \psi_{La}^{\dagger} ( t, \mathbf{x} ) ,\psi_{Lb}^{\dagger} ( t, \mathbf{x}^{\prime} ) \} = 0 , \quad \{ \psi_{La} ( t, \mathbf{x} ) ,\psi_{Lb}^{\dagger} ( t, \mathbf{x}^{\prime} ) \} = \delta_{ab} \delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} )
```

(b) Write down the equations of motion. In momentum space a general solution can be written as

```math
\psi_{L} ( x ) = u ( p ) e^{ip \cdot x} + v ( p ) e^{- ip \cdot x}
```

Using this notation, write down a complete basis of solutions in the rest frame $`\mathbf{p} = 0`$.

The equations of motion are given by:

```math
i\sigma^{\mu} \partial_{\mu} \psi_{L} - m\sigma^{2} \psi_{L}^{*} = 0 , \quad - i\partial_{\mu} \psi_{L}^{\dagger} \sigma^{\mu} - m\psi_{L}^{T} \sigma^{2} = 0
```

Using the ansatz $`\psi_{L} ( x ) = u ( p ) e^{ip \cdot x} + v ( p ) e^{- ip \cdot x}`$, we obtain the momentum space equation

```math
[ - p_{\mu} \sigma^{\mu} u_{L} ( p ) - m\sigma^{2} v_{L}^{*} ( p ) ] e^{ip \cdot x} + [ p_{\mu} \sigma^{\mu} v_{L} ( p ) - m\sigma^{2} u_{L}^{*} ( p ) ] e^{- ip \cdot x} = 0
```

Both positive and negative frequency parts must vanish independently, which gives

```math
p_{\mu} \sigma^{\mu} u_{L} ( p ) + m\sigma^{2} v_{L}^{*} ( p ) = 0 , \quad p_{\mu} \sigma^{\mu} v_{L} ( p ) - m\sigma^{2} u_{L}^{*} ( p ) = 0
```

Note that these are not independent: the first equation implies the second, as

```math
p_{\mu} \sigma^{\mu} v_{L} = - \frac{1}{m} ( p \cdot \sigma ) \sigma_{2} ( p \cdot \sigma )^{*} u_{L}^{*} = - \frac{1}{m} ( p \cdot \sigma ) ( p \cdot \bar{\sigma} ) \sigma_{2} u_{L}^{*} = - m\sigma_{2} u_{L}^{*}
```

where in the first equality we use the complex conjugate form of $`p_{\mu} \sigma^{\mu} u_{L} ( p ) + m\sigma^{2} v_{L}^{*} ( p ) = 0`$, in the second we use from Problem Set 9 that $`\sigma_{2} \sigma^{*} \sigma_{2} = - \sigma_{2}`$, and in the last equality we use that $`( p \cdot \sigma ) ( p \cdot \bar{\sigma} ) = m^{2}`$.

Thus, without loss of generality, we look for solutions to $`p_{\mu} \sigma^{\mu} u_{L} ( p ) + m\sigma^{2} v_{L}^{*} ( p ) = 0`$. In the rest frame, this becomes

```math
u_{L} ( \mathbf{0} ) = \sigma_{2} v_{L} ( \mathbf{0} )^{*} \Longrightarrow \quad v_{L} ( \mathbf{0} ) = - \sigma_{2} u_{L}^{*} ( \mathbf{0} )
```

This relates $`v_{L}`$ to $`u_{L}`$. We still have the freedom to specify the polarization $`u_{L} ( \mathbf{0} )`$. First, consider the normalized eigenvectors $`\xi_{\{ s \in \pm \}}`$ of $`\sigma^{3}`$. That is, $`\sigma^{3} \xi_{\pm} = \pm 1`$, and $`\xi_{s}^{\dagger} \xi_{r} = \delta_{rs}`$. We let this be our solution space of $`u_{L} ( \mathbf{0} )`$, and set:

```math
u_{Ls} ( \mathbf{0} ) = \sqrt{m} \xi_{s} , \quad v_{Ls} = - \sqrt{m} \sigma^{2} \xi_{s} , \quad \xi_{+} = \begin{pmatrix} 1 \\ 0 \end{pmatrix} , \quad \xi_{-} = \begin{pmatrix} 0 \\ 1 \end{pmatrix}
```

These are normalized so that $`u_{Lr}^{\dagger} ( \mathbf{0} ) u_{Lr} ( \mathbf{0} ) = m\delta_{rs}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_10sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_10sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a> <sup>(c) Verify the following expresssions give a complete basis of solutions for general p:</sup>

```math
u_{s} ( p ) = \sqrt{- p \cdot \bar{\sigma}} \xi_{s} , \quad v_{s} ( p ) = - \sqrt{- p \cdot \bar{\sigma}} \sigma^{2} \xi_{s}
```

where $`\xi_{s} , s = \pm`$ are respectively eigenvectors of $`\sigma^{3}`$ with eigenvalues $`\pm 1`$.

By the discussion in (b), to check these spinors are solutions of the equations of motion, it is sufficient to check that $`p \cdot \sigma u_{L} ( p ) + m\sigma^{2} v_{L}^{*} ( p ) = 0`$. We compute:

```math
p \cdot \sigma u_{L} ( p ) + m\sigma^{2} v_{L}^{*} ( p ) = ( p \cdot \sigma ) ( - p \cdot \bar{\sigma} )^{1 / 2} \xi_{s} + m\sigma^{2} ( - \sqrt{- p \cdot \bar{\sigma}} \sigma^{2} \xi_{s} )^{*}
```

```math
= - ( - p \cdot \sigma )^{1 / 2} ( - p \cdot \sigma )^{1 / 2} ( - p \cdot \bar{\sigma} )^{1 / 2} \xi_{s} + m\sigma^{2} ( \sqrt{- p \cdot \bar{\sigma}} )^{*} \sigma^{2} \xi_{s}
```

```math
= - m \sqrt{- p \cdot \sigma} \xi_{s} + m ( \sqrt{- p \cdot \sigma} ) \xi_{s} = 0
```

In the second line we use $`p \cdot \sigma = - ( - p \cdot \sigma )^{1 / 2} ( - p \cdot \sigma )^{1 / 2}`$. In the third line, we use that $`\sqrt{- p \cdot \sigma} \sqrt{- p \cdot \bar{\sigma}} = m`$. We also use that $`\sigma^{2} ( \sqrt{- p \cdot \bar{\sigma}} )^{*} \sigma^{2} = \sqrt{- p \cdot \sigma}`$: this can be showed by expanding the square root as a Taylor series, and repeatedly applying the identity $`\sigma_{2} \sigma^{*} \sigma_{2} = - \sigma_{2}`$ from Problem Set 9.

We show that $`u_{s} ( p )`$ give a complete basis of solutions for any $`p`$. Solutions only exist on the mass-shell, so without loss of generality consider any fixed $`p = ( \omega_{\mathbf{p}} , \mathbf{p} )`$. It follows from the discussion in (b) that the solution space is 2-dimensional. Furthermore,

```math
u_{+}^{\dagger} ( \mathbf{p} ) u_{-} ( - \mathbf{p} ) = \xi_{+} \sqrt{- p \cdot \bar{\sigma}}^{\dagger} \sqrt{- p \cdot \sigma} \xi_{-} = \xi_{+} \sqrt{- p \cdot \bar{\sigma}} \sqrt{- p \cdot \sigma} \xi_{-} = m\xi_{+} \xi_{-} = 0
```

Therefore, the $`u_{\pm} ( \mathbf{p} )`$ are always orthogonal. Since neither vanish for any $`\mathbf{p}`$, they are always linearly independent, and thus span the solution space for given momentum.

(d) Write down the mode expansion for the quantum operator $`\psi_{L}`$<br>
The mode expansion is given by

```math
\psi_{L} ( x ) = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\mathbf{k}}^{( s )} u_{Ls} ( \mathbf{k} ) e^{ik \cdot x} + a_{\mathbf{k}}^{\dagger ( s )} v_{Ls} ( \mathbf{k} ) e^{- ik \cdot x} \right)
```

```math
\psi_{L}^{\dagger} ( x ) = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\mathbf{k}}^{\dagger ( s )} u_{Ls}^{\dagger} ( \mathbf{k} ) e^{- ik \cdot x} + a_{\mathbf{k}}^{( s )} v_{Ls}^{\dagger} ( \mathbf{k} ) e^{ik \cdot x} \right)
```

where the relation between $`u_{L} ( \mathbf{p} )`$ and $`v_{L} ( \mathbf{p} )`$ is given in part (b).

(e) Define the vacuum and construct the single particle states, with proper normalization. Discuss the differences between the particles in this theory and those of the Dirac theory.

The vacuum is defined by the state annihilated by all the $`a_{\mathbf{k}}^{( s )}`$’s, i.e. $`a_{\mathbf{k}}^{( s )} | 0 \rangle = 0`$.

The single particle states are defined as usual (with Lorentz invariant inner product):

```math
| k,s \rangle = \sqrt{2 \omega_{\mathbf{k}}} a_{\mathbf{k}}^{\dagger ( s )} | 0 \rangle
```

Note that the theory for Majoranas (as constrasted with the Dirac theory) has only particles with no antiparticles. Equivalently, each particle is its own antiparticle.

<div align="right"><a href="pdf/mit8_323_s23_pset_10sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_10sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

## <a id="s-question-3-gaussian-integrals-for-grassmann-variables-16-points"></a>Question 3: Gaussian Integrals for Grassmann Variables (16 points)

Show the following identities:

```math
\int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) e^{- \theta_{i}^{*} A_{ij} \theta_{j}} = \det A
```

```math
\int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) \theta_{k} \theta_{l}^{*} e^{- \theta_{i}^{*} A_{ij} \theta_{j}} = ( A^{- 1} )_{kl} \det A
```

We first expand out the exponential as a Taylor series:

```math
e^{- \theta_{i}^{*} A_{ij} \theta_{j}} = \sum_{n = 1}^{\infty} \frac{( - 1 )^{n}}{n !} \prod_{k = 1}^{n} A_{i_{k} j_{k}} \theta_{i_{k}}^{*} \theta_{j_{k}} = \sum_{n = 1}^{\infty} \frac{1}{n !} \prod_{k = 1}^{n} A_{i_{k} j_{k}} \theta_{j_{k}} \theta_{i_{k}}^{*}
```

Note that any term of order $`k>N`$ will vanish: there must be at least 2 of some $`\theta_{k}`$, thus the term is zero because $`\theta_{k}^{2} = 0`$. Furthermore, any term with $`k<N`$ vanishes when taking the $`2 N`$ integrals, because

<span class="fix" data-was="&#36;&#96;d\theta 1 = 0&#96;&#36;" data-by="Claude">$`\int d\theta \, 1 = 0`$</span>. Therefore only the $`N`$th order term survives:

<!-- pdf2md:fix \int \int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) e^{- \theta_{i}^{*} A_{ij} \theta_{j}} = \frac{1}{N !} A_{i_{1} j_{1}} \cdots A_{i_{N} j_{N}} \int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) ( \theta_{j_{1}} \theta_{i_{1}}^{*} ) \cdots ( \theta_{j_{N}} \theta_{i_{N}}^{*} ) -->

```math
\int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) e^{- \theta_{i}^{*} A_{ij} \theta_{j}} = \frac{1}{N !} A_{i_{1} j_{1}} \cdots A_{i_{N} j_{N}} \int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) ( \theta_{j_{1}} \theta_{i_{1}}^{*} ) \cdots ( \theta_{j_{N}} \theta_{i_{N}}^{*} )
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The integral sign of the sentence above (∫dθ 1 = 0) had come out at the head of this equation; it is back in the sentence.

```math
= \frac{( - 1 )^{N ( N - 1 ) / 2}}{N !} A_{i_{1} j_{1}} \cdots A_{i_{N} j_{N}} \int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) ( \theta_{j_{1}} \cdots \theta_{j_{N}} ) ( \theta_{i_{1}}^{*} \cdots \theta_{i_{N}}^{*} )
```

```math
= \frac{( - 1 )^{N ( N - 1 ) / 2}}{N !} A_{i_{1} j_{1}} \cdots A_{i_{N} j_{N}} \int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) \epsilon_{j_{1} \cdots j_{N}} \epsilon_{i_{1} \cdots i_{N}} ( \theta_{1} \cdots \theta_{N} ) ( \theta_{1}^{*} \cdots \theta_{N}^{*} )
```

```math
= \frac{1}{N !} A_{i_{1} j_{1}} \cdots A_{i_{N} j_{N}} \epsilon_{j_{1} \cdots j_{N}} \epsilon_{i_{1} \cdots i_{N}} \int d\theta_{N}^{*} d\theta_{N} \cdots d\theta_{1}^{*} d\theta_{1} ( \theta_{1} \theta_{1}^{*} ) \cdots ( \theta_{N} \theta_{N}^{*} )
```

```math
= \frac{1}{N !} \epsilon_{i_{1} \cdots i_{N}} \epsilon_{j_{1} \cdots j_{N}} A_{i_{1} j_{1}} \cdots A_{i_{N} j_{N}} = \det A
```

In line 2, we have moved all of the $`\theta`$’s to the left and $`\theta^{*}`$’s to the right, picking up a total factor of $`( - 1 )^{( N - 1 ) + ( N - 2 ) + \cdots + 1} = ( - 1 )^{N ( N - 1 ) / 2}`$. In line 3 we use that $`\theta_{i_{1}} \cdots \theta_{i_{N}} = \epsilon_{i_{1} \cdots i_{N}} \theta_{1} \cdots \theta_{N}`$, and likewise for the $`\theta^{*}`$’s. In line 4 we change the order of the Grassmann variables again, picking up another factor of $`( - 1 )^{N ( N - 1 ) / 2}`$ cancelling the factor from before. Note also that it doesn’t matter what order we place the $`d\theta_{i}^{*} d\theta_{i}`$’s, since pairs of Grassmann variables always commute with each other. In line 5 we do the Grassmann integrals successively. Finally we recognize the Leibniz formula for the determinant.

To obtain the second equation, we differentiate both sides of the first equation by $`A_{lk}`$. On the left hand side we get

```math
\int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) e^{- \theta_{i}^{*} A_{ij} \theta_{j}} ( - \theta_{l}^{*} \theta_{k} ) = \int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) e^{- \theta_{i}^{*} A_{ij} \theta_{j}} \theta_{k} \theta_{l}^{*}
```

On the right-hand side we can Jacobi’s formula, $`\delta \det A = \det A \operatorname{Tr} ( A^{- 1} \delta A ) = ( A^{- 1} )_{kl} \det A`$, for $`\delta A`$ zero everywhere except the $`kl`$-th entry. Therefore,

```math
\int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) e^{- \theta_{i}^{*} A_{ij} \theta_{j}} \theta_{k} \theta_{l}^{*} = ( A^{- 1} )_{kl} \det A
```

<div align="right"><a href="pdf/mit8_323_s23_pset_10sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_10sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

## <a id="s-question-4-yukawa-theory-24-points"></a>Question 4: Yukawa Theory (24 points)

Consider the Yukawa theory discussed in lecture,

```math
\mathcal{L} = - \frac{1}{2} ( \partial \phi )^{2} - \frac{1}{2} m^{2} \phi^{2} = i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi = g\phi \bar{\psi} \psi
```

Denote the propagator of a $`\phi`$ particle by a dashed line, and that of $`\psi`$ by a solid line (with arrow). We will call $`p`$ the particle excitation of $`\psi`$, and $`\bar{p}`$ the antiparticle excitation of $`\psi`$.

(a) Consider the process

```math
\bar{p} + \bar{p} \to \bar{p} + \bar{p}
```

Draw the lowest order Feynman diagrams, and write down the corresponding scattering amplitude. Take the initial and final states to have momenta and polarizations $`( p_{1} ,s_{1} ) ( p_{2} ,s_{2} )`$ and $`( p_{1}^{\prime} ,s_{1}^{\prime} ) ( p_{2}^{\prime} ,s_{2}^{\prime} )`$ respectively.

We identify the Mandelstam variables $`s = - ( p_{1} + p_{2} )^{2} , t = - ( p_{1} - p_{1}^{\prime} )^{2}`$, and $`u = - ( p_{1} - p_{2}^{\prime} )^{2}`$.

There is an $`t`$-channel and a $`u`$-channel diagram. Using the Feynman rules, the amplitude is:

```math
\mathcal{M} = ig^{2} \left[ \frac{\bar{v}_{s_{1}} ( p_{1} ) v_{s_{1}^{\prime}} ( p_{1}^{\prime} ) \bar{v}_{s_{2}} ( p_{2} ) v_{s_{2}^{\prime}} ( p_{2}^{\prime} )}{( p_{1} - p_{1}^{\prime} )^{2} + m_{\phi}^{2} - i\epsilon} - \frac{\bar{v}_{s_{1}} ( p_{1} ) v_{s_{2}^{\prime}} ( p_{2}^{\prime} ) \bar{v}_{s_{2}} ( p_{2} ) v_{s_{1}^{\prime}} ( p_{1}^{\prime} )}{( p_{1} - p_{2}^{\prime} )^{2} + m_{\phi}^{2} - i\epsilon} \right]
```

```math
= - ig^{2} \left[ \frac{\bar{v}_{s_{1}} ( p_{1} ) v_{s_{1}^{\prime}} ( p_{1}^{\prime} ) \bar{v}_{s_{2}} ( p_{2} ) v_{s_{2}^{\prime}} ( p_{2}^{\prime} )}{t - m_{\phi}^{2} + i\epsilon} - \frac{\bar{v}_{s_{1}} ( p_{1} ) v_{s_{2}^{\prime}} ( p_{2}^{\prime} ) \bar{v}_{s_{2}} ( p_{2} ) v_{s_{1}^{\prime}} ( p_{1}^{\prime} )}{u - m_{\phi}^{2} + i\epsilon} \right]
```

![Figure 1 (p. 5)](images/mit8_323_s23_pset_10sol-fig-p005-1.svg)

_Figure 1 (p. 5)_

<div align="center">

Figure 1: $`\bar{p} \bar{p} \to \bar{p} \bar{p}`$ scattering

</div>

(b) Consider the process

```math
p + \bar{p} \to \phi + \phi
```

Draw the lowest order Feynman diagrams, and write down the corresponding scattering amplitude. Take the initial and final states to have momenta and polarizations $`( p_{1} ,s_{1} ) ( p_{2} ,s_{2} )`$ and $`p_{1}^{\prime} , p_{2}^{\prime}`$. There is an $`t`$-channel and a $`u`$-channel diagram. Using the Feynman rules, the amplitude is:

```math
\mathcal{M} = g^{2} \left[ \frac{\bar{v}_{s_{2}} ( p_{2} ) ( m_{p} + i ( {p\!\!\!/}_{1} - {p\!\!\!/}_{1}^{\prime} ) ) u_{s_{1}} ( p_{1} )}{t - m_{p}^{2} + i\epsilon} + \frac{\bar{v}_{s_{2}} ( p_{2} ) ( m_{p} + i ( {p\!\!\!/}_{1} - {p\!\!\!/}_{2}^{\prime} ) ) u_{s_{1}} ( p_{1} )}{u - m_{p}^{2} + i\epsilon} \right]
```

We have made use of the expression for the fermion propagator, $`- \frac{1}{i {k\!\!\!/} - m + i\epsilon} = \frac{m + i {k\!\!\!/}}{k^{2} + m^{2} - i\epsilon}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_10sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_10sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a> <sup>p φ p φ</sup>

![Figure 2 (p. 6)](images/mit8_323_s23_pset_10sol-fig-p006-1.svg)

_Figure 2 (p. 6)_

<div align="center">

Figure 2: $`p \bar{p} \to \phi \phi`$ scattering

</div>

(c) Consider the process

```math
p + \phi \to p + \phi
```

Draw the lowest order Feynman diagrams, and write down the corresponding scattering amplitude. Take the initial and final states to have momenta and polarizations $`( p_{1} ,s_{1} ) , p_{2}`$ and $`( p_{1}^{\prime} ,s_{1}^{\prime} ) , p_{2}^{\prime}`$. There is an $`s`$-channel and a $`u`$-channel diagram. Using the Feynman rules, the amplitude is:

```math
\mathcal{M} = g^{2} \left[ \frac{\bar{u}_{s_{1}^{\prime}} ( p_{1}^{\prime} ) ( m_{p} + i ( {p\!\!\!/}_{1} + {p\!\!\!/}_{2} ) ) u_{s_{1}} ( p_{1} )}{s - m_{p}^{2} + i\epsilon} + \frac{\bar{u}_{s_{1}^{\prime}} ( p_{1}^{\prime} ) ( m_{p} + i ( {p\!\!\!/}_{1} - {p\!\!\!/}_{2}^{\prime} ) ) u_{s_{1}} ( p_{1} )}{u - m_{p}^{2} + i\epsilon} \right]
```

![Figure 3 (p. 6)](images/mit8_323_s23_pset_10sol-fig-p006-2.svg)

_Figure 3 (p. 6)_

<div align="center">

Figure 3: $`p\phi \to p\phi`$ scattering

</div>


---

[← Problem Set 10](57-problem-set-10.md) · [Contents](00-contents.md) · [Problem Set 11 →](59-problem-set-11.md)
