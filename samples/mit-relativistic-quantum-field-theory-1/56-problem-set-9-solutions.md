[← Problem Set 9](55-problem-set-9.md) · [Contents](00-contents.md) · [Problem Set 10 →](57-problem-set-10.md)

---

# Problem Set 9 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_09sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-9-solutions"></a>8.323 Problem Set 9 Solutions

**April 18, 2023**

</div>

<a id="question-1"></a>**Question 1: Some Identities (10 points)**<br>
Define $`\gamma^{5}`$ as

```math
\gamma^{5} = i\gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3}
```

Show it has the following properties: (a) $`( \gamma^{5} )^{\dagger} = \gamma^{5}`$ and $`( \gamma^{5} )^{2} = 1`$<br>
We compute:

```math
( \gamma^{5} )^{\dagger} = - i ( \gamma^{3} )^{\dagger} ( \gamma^{2} )^{\dagger} ( \gamma^{1} )^{\dagger} ( \gamma^{0} )^{\dagger} = - i ( \gamma^{0} \gamma^{3} \gamma^{0} ) ( \gamma^{0} \gamma^{2} \gamma^{0} ) ( \gamma^{0} \gamma^{1} \gamma^{0} ) ( \gamma^{0} \gamma^{0} \gamma^{0} )
```

```math
= - ( - 1 )^{4} i\gamma^{0} \gamma^{3} \gamma^{2} \gamma^{1} = - i ( - 1 )^{3} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} = \gamma^{5}
```

In the 2nd equality we use that $`( \gamma^{0} )^{2} = - 1`$. In the 4th equality we use the anticommutation properties of the gamma matrices.

Furthermore,

```math
( \gamma^{5} )^{2} = - \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} = - ( - 1 )^{3} ( - 1 )^{2} ( - 1 )^{1} \gamma^{0} \gamma^{0} \gamma^{1} \gamma^{1} \gamma^{2} \gamma^{2} \gamma^{3} \gamma^{3} = - \eta^{0 0} \eta^{1 1} \eta^{2 2} \eta^{3 3} = - 1
```

In the 3rd equality we use $`( \gamma^{\mu} )^{2} = \tfrac{1}{2} \{ \gamma^{\mu} ,\gamma^{\nu} \} = \eta^{\mu \nu}`$ (no sum over $`\mu`$).

```math
( b ) \{ \gamma^{5} ,\gamma^{\mu} \} = 0 \text{ and } \operatorname{Tr} \gamma^{5} = 0
```

This is not difficult to compute for each $`\mu = 0 , 1 , 2 , 3`$. Using the anticommutation relations, we have:

```math
\{ \gamma^{5} ,\gamma^{0} \} = i ( \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{0} + \gamma^{0} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} ) = i ( ( - 1 )^{3} \gamma^{0} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} + \gamma^{0} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} ) = 0
```

```math
\{ \gamma^{5} ,\gamma^{1} \} = i ( \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{1} + \gamma^{1} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} ) = i ( ( - 1 )^{2} \gamma^{0} \gamma^{1} \gamma^{1} \gamma^{2} \gamma^{3} + ( - 1 ) \gamma^{0} \gamma^{1} \gamma^{1} \gamma^{2} \gamma^{3} ) = 0
```

```math
\{ \gamma^{5} ,\gamma^{2} \} = i ( \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{2} + \gamma^{2} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} ) = i ( ( - 1 ) \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{2} \gamma^{3} + ( - 1 )^{2} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{2} \gamma^{3} ) = 0
```

```math
\{ \gamma^{5} ,\gamma^{3} \} = i ( \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{3} + \gamma^{3} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} ) = i ( \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{3} + ( - 1 )^{3} \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{3} ) = 0
```

Furthermore,

```math
\operatorname{Tr} \gamma^{5} = \operatorname{Tr} ( \gamma^{5} \gamma^{0} \gamma_{0} ) = \frac{1}{2} ( \operatorname{Tr} ( \gamma^{5} \gamma^{0} \gamma_{0} ) + \operatorname{Tr} ( \gamma_{0} \gamma^{0} \gamma^{5} ) )
```

```math
= \frac{1}{2} ( \operatorname{Tr} ( \gamma^{5} \gamma^{0} \gamma_{0} ) + \operatorname{Tr} ( \gamma^{0} \gamma^{5} \gamma_{0} ) ) = \frac{1}{2} \operatorname{Tr} ( \{ \gamma^{5} ,\gamma^{0} \} \gamma_{0} \} = 0
```

In the 3rd equality we use the cyclicity of the trace, and in the last equality we use the previous result that $`\{ \gamma^{5} ,\gamma^{0} \} = 0`$. Note that instead of $`\gamma^{0}`$ we could have chosen any $`\gamma^{\mu}`$ matrix.

<div align="right"><a href="pdf/mit8_323_s23_pset_09sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_09sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

<a id="question-2"></a>**Question 2: Feynman Propagator for Dirac Spinors (10 points)**<br>
Show that the Feynman Green function

```math
D_{F}^{\alpha \beta} ( x - y ) = \langle 0 | T \psi_{\alpha} ( x ) \bar{\psi}_{\beta} ( y ) | 0 \rangle = i ( {\partial\!\!\!/} + m )_{\alpha \beta} G_{F} ( x - y )
```

where $`G_{F}`$ is the Feynman propagator for a free complex scalar of the same mass $`m`$.

We start by computing the Wightman function using the mode expansion of $`\psi`$.

```math
\langle 0 | \psi_{\alpha} ( x ) \bar{\psi}_{\beta} ( y ) | 0 \rangle = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \langle 0 | a_{\mathbf{k}}^{r} a_{\mathbf{k}^{\prime}}^{\dagger s} | 0 \rangle u_{\alpha}^{r} ( \mathbf{k} ) \bar{u}_{\beta}^{s} ( \mathbf{k}^{\prime} ) e^{i ( k \cdot x - k^{\prime} \cdot y )}
```

<!-- pdf2md:fix = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \delta_{rs} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) u_{\alpha}^{r} ( \mathbf{k} ) \bar{u}_{\beta}^{s} ( \mathbf{k}^{\prime} ) e^{i ( k \cdot x - k^{\prime} \cdot y )} = \int \frac{d^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \Lambda_{\alpha \beta}^{+} ( \mathbf{k} ) e^{ik \cdot ( x - y )} -->

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \delta_{rs} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) u_{\alpha}^{r} ( \mathbf{k} ) \bar{u}_{\beta}^{s} ( \mathbf{k}^{\prime} ) e^{i ( k \cdot x - k^{\prime} \cdot y )} = \int \frac{d^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \Lambda_{\alpha \beta}^{+} ( \mathbf{k} ) e^{ik \cdot ( x - y )}
```

```math
= i ( {\partial\!\!\!/} + m )_{\alpha \beta} \int \frac{d^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{ik \cdot ( x - y )} = i ( {\partial\!\!\!/} + m )_{\alpha \beta} G_{+} ( x - y )
```

In the 3nd equality we use the identity

```math
\sum_{s} u_{\alpha}^{s} ( \mathbf{k} ) \bar{u}_{\beta}^{s} ( \mathbf{k} ) = \Lambda_{\alpha \beta}^{+} ( \mathbf{k} ) = i ( i {k\!\!\!/} + m )_{\alpha \beta}
```

In the last equality we identify $`G_{+} ( x - y ) = \int \tfrac{d^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{ik \cdot ( x - y )}`$.

Similarly, we have:

```math
\langle 0 | \bar{\psi}_{\beta} ( y ) \psi_{\alpha} ( x ) | 0 \rangle = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \langle 0 | c_{\mathbf{k}}^{s} c_{\mathbf{k}^{\prime}}^{\dagger r} | 0 \rangle v_{\alpha}^{r} ( \mathbf{k} ) \bar{v}_{\beta}^{s} ( \mathbf{k}^{\prime} ) e^{- i ( k \cdot x - k^{\prime} \cdot y )}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \delta_{rs} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) v_{\alpha}^{r} ( \mathbf{k} ) \bar{v}_{\beta}^{s} ( \mathbf{k}^{\prime} ) e^{- i ( k \cdot x - k^{\prime} \cdot y )} = \int \frac{d^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \Lambda_{\alpha \beta}^{-} ( \mathbf{k} ) e^{- ik \cdot ( x - y )}
```

```math
= - i ( {\partial\!\!\!/} + m )_{\alpha \beta} \int \frac{d^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- ik \cdot ( x - y )} = - i ( {\partial\!\!\!/} + m )_{\alpha \beta} G_{+} ( y - x )
```

Now we compute the Feynman Green’s function:

```math
D_{F}^{\alpha \beta} ( x - y ) = \theta ( x^{0} - y^{0} ) \langle 0 | \psi^{\alpha} ( x ) \bar{\psi}^{\beta} ( y ) | 0 \rangle - \theta ( y^{0} - x^{0} ) \langle 0 | \bar{\psi}^{\beta} ( y ) \psi^{\alpha} ( x ) | 0 \rangle
```

```math
= \theta ( x^{0} - y^{0} ) i ( {\partial\!\!\!/}_{x} + m )^{\alpha \beta} G_{+} ( x - y ) + \theta ( y^{0} - x^{0} ) i ( {\partial\!\!\!/}_{x} + m )^{\alpha \beta} G_{+} ( y - x )
```

```math
= i ( {\partial\!\!\!/}_{x} + m )^{\alpha \beta} G_{F} ( x - y ) - i ( {\partial\!\!\!/}_{x} \theta ( x^{0} - y^{0} ) ) G_{+} ( x - y ) - i ( {\partial\!\!\!/}_{x} \theta ( y^{0} - x^{0} ) ) G_{+} ( y - x )
```

```math
= i ( {\partial\!\!\!/}_{x} + m )^{\alpha \beta} G_{F} ( x - y ) - i\gamma^{0} ( \delta ( x^{0} - y^{0} ) G_{+} ( x - y ) - \delta ( x^{0} - y^{0} ) G_{+} ( y - x ) )
```

```math
= i ( {\partial\!\!\!/}_{x} + m )^{\alpha \beta} G_{F} ( x - y )
```

In the second last line we use that $`\partial_{x^{0}} \theta ( x^{0} - y^{0} ) = - \partial_{x^{0}} \theta ( y^{0} - x^{0} ) = \delta ( x^{0} - y^{0} )`$. In the last line, we use that $`G_{+} ( 0 , \mathbf{x} - \mathbf{y} ) = G_{+} ( 0 , \mathbf{y} - \mathbf{x} )`$, which can easily be seen from the formula for $`G_{+}`$ above. This leaves us with the resired result.

<div align="right"><a href="pdf/mit8_323_s23_pset_09sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_09sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="question-3"></a>**Question 3: Chiral and Majorana Fermions. (50 points)**<br>
We consider the chiral representation, and write a Dirac spinor in terms of 2 chiral spinors $`\psi_{L} , \psi_{R}`$ as

```math
\psi = \begin{pmatrix} \psi_{L} \\ \psi_{R} \end{pmatrix}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(a) </span>Show that under a rotation with parameters $`\omega_{ij} = \epsilon_{ijk} \theta_{k} , \psi_{L,R}`$ transform as

```math
\psi_{L}^{\prime} ( x^{\prime} ) = e^{\tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} \psi_{L} ( x ) , \quad \psi_{R}^{\prime} ( x^{\prime} ) = e^{\tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} \psi_{R} ( x )
```

</div>

A Dirac fermion transforms as

```math
\psi^{\prime} ( x^{\prime} ) = S ( \Lambda ) \psi ( x ) = e^{- \tfrac{i}{2} \omega_{\mu \nu} \Sigma^{\mu \nu}} \psi ( x )
```

In the chiral basis,

```math
\Sigma^{ij} = \frac{i}{4} \left[ \begin{pmatrix} 0 & i \bar{\sigma}^{i} \\ i\sigma^{i} & 0 \end{pmatrix} , \begin{pmatrix} 0 & i \bar{\sigma}^{j} \\ i\sigma^{j} & 0 \end{pmatrix} \right] = \frac{i}{4} \begin{pmatrix} [ \sigma^{i} , \sigma^{j} ] & 0 \\ 0 & [ \sigma^{i} , \sigma^{j} ] \end{pmatrix}
```

Therefore for a rotation,

```math
\psi_{L}^{\prime} ( x^{\prime} ) = e^{\tfrac{1}{8} \omega_{ij} [ \sigma^{i} ,\sigma^{j} ]} \psi_{L} ( x ) = e^{\tfrac{1}{8} \epsilon_{ijk} \theta_{k} ( 2 i\epsilon_{ijl} \sigma_{l} )} \psi_{L} ( x ) = e^{\tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} \psi_{L} ( x )
```

```math
\psi_{R}^{\prime} ( x^{\prime} ) = e^{\tfrac{1}{8} \omega_{ij} [ \sigma^{i} ,\sigma^{j} ]} \psi_{R} ( x ) = e^{\tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} \psi_{R} ( x )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that under a boost with parameters $`\omega_{0 i} = \beta_{i} , \psi_{L,R}`$ transform as

```math
\psi_{L}^{\prime} ( x^{\prime} ) = e^{- \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{L} ( x ) , \quad \psi_{R}^{\prime} ( x^{\prime} ) = e^{+ \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{R} ( x )
```

</div>

Proceeding analogously, in the chiral basis,

```math
\Sigma^{0 i} = \frac{i}{4} \left[ \begin{pmatrix} 0 & i \\ i & 0 \end{pmatrix} , \begin{pmatrix} 0 & i \bar{\sigma}^{i} \\ i\sigma^{i} & 0 \end{pmatrix} \right] = - \frac{i}{2} \begin{pmatrix} \sigma^{i} & 0 \\ 0 & - \sigma^{i} \end{pmatrix} = - \Sigma^{i 0}
```

Therefore for a boost,

```math
\psi_{L}^{\prime} ( x^{\prime} ) = e^{- \tfrac{1}{4} ( \omega_{0 i} \sigma^{i} - \omega_{i 0} \sigma^{i} )} \psi_{L} ( x ) = e^{- \tfrac{1}{2} \beta_{i} \sigma^{i}} \psi_{L} ( x ) = e^{- \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{L} ( x )
```

```math
\psi_{R}^{\prime} ( x^{\prime} ) = e^{+ \tfrac{1}{4} ( \omega_{0 i} \sigma^{i} - \omega_{i 0} \sigma^{i} )} \psi_{L} ( x ) = e^{+ \tfrac{1}{2} \beta_{i} \sigma^{i}} \psi_{R} ( x ) = e^{+ \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{R} ( x )
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(c) </span>The Lagrangian density fo the Dirac theory contains a mass term of the form

```math
\mathcal{L} = \cdots + im \bar{\psi} \psi = \cdots - m ( \psi_{L}^{\dagger} \psi_{R} + \psi_{R}^{\dagger} \psi_{L} )
```

Using the transformations in (a), (b), show that the mass term is Lorentz invariant, while a term of the form $`m\psi_{L}^{\dagger} \psi_{L}`$ or $`m\psi_{R}^{\dagger} \psi_{R}`$ is not.

</div>

We expand the Lagrangian into chiral spinors, in the chiral representation:

```math
\mathcal{L} = - i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi = - i ( \psi_{L}^{\dagger} ,\psi_{R}^{\dagger} ) \begin{pmatrix} 0 & i \\ i & 0 \end{pmatrix} \begin{pmatrix} - m & i \bar{\sigma}^{\mu} \partial_{\mu} \\ i\sigma^{\mu} \partial_{\mu} & - m \end{pmatrix} \begin{pmatrix} \psi_{L} \\ \psi_{R} \end{pmatrix}
```

```math
= i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} + i\psi_{L}^{\dagger} \bar{\sigma}^{\mu} \partial_{\mu} \psi_{L} - m ( \psi_{L}^{\dagger} \psi_{R} + \psi_{R}^{\dagger} \psi_{L} )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_09sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_09sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

Under a rotation, $`( \psi_{L} ,\psi_{R} ) \to ( e^{\tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} \psi_{L} ,e^{\tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} \psi_{R} )`$, and $`( \psi_{L}^{\dagger} ,\psi_{R}^{\dagger} ) \to ( \psi_{L}^{\dagger} e^{- \tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} ,\psi_{R}^{\dagger} e^{- \tfrac{i}{2} \boldsymbol{\theta} \cdot \boldsymbol{\sigma}} )`$ by Hermiticity. The mass terms are both invariant. Under a boost, $`( \psi_{L} ,\psi_{R} ) \to ( e^{- \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{L} ,e^{+ \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{R} )`$, and $`( \psi_{L}^{\dagger} ,\psi_{R}^{\dagger} ) \to ( \psi_{L}^{\dagger} e^{- \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} ,\psi_{R}^{\dagger} e^{+ \tfrac{1}{2} \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} )`$. The mass terms are again invariant, establishing full Lorentz invariance.

However, under a boost $`\psi_{L}^{\dagger} \psi_{L}`$ or $`\psi_{R}^{\dagger} \psi_{R}`$ are not invariant:

```math
\psi_{L}^{\dagger} \psi_{L} \to \psi_{L}^{\dagger} e^{- \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{L} , \quad \psi_{R}^{\dagger} \psi_{R} \to \psi_{R}^{\dagger} e^{+ \boldsymbol{\beta} \cdot \boldsymbol{\sigma}} \psi_{R}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(d) </span>The discussion in (c) may give the impression that it is not possible to write down a mass term with $`\psi_{L}`$ or $`\psi_{R}`$ alone. This is possible, with some more sophistication. For this purpose, first show that

```math
\sigma^{2} \vec{\sigma} \sigma^{2} = - \vec{\sigma}^{*}
```

From this, show that $`\sigma^{2} \psi_{L}^{*}`$ transforms under Lorentz transformations in the same was as $`\psi_{R}`$.

</div>

We can check directly, either by explicit multiplication or using $`\{ \sigma^{i} ,\sigma^{j} \} = 2 \delta^{ij}`$, that

```math
\sigma^{2} \sigma^{1} \sigma^{2} = - \sigma^{1} = - ( \sigma^{1} )^{*} , \quad \sigma^{2} \sigma^{3} \sigma^{2} = - \sigma^{3} = - ( \sigma^{3} )^{*} , \quad \sigma^{2} \sigma^{2} \sigma^{2} = \sigma^{2} = - ( \sigma^{2} )^{*}
```

Now consider the transformation properties of $`\sigma^{2} \psi_{L}^{*}`$.

Under rotations,

```math
\sigma^2 \psi_L^{'*}(x') = \sigma^2 (e^{\frac{i}{2}\boldsymbol{\theta}\cdot\boldsymbol{\sigma}})^* \psi_L^*(x) = \sigma^2 e^{-\frac{i}{2}\boldsymbol{\theta}\cdot\boldsymbol{\sigma}^*} \sigma^2 \sigma^2 \psi_L^*(x) = e^{\frac{i}{2}\boldsymbol{\theta}\cdot\boldsymbol{\sigma}^*} \sigma^2 \psi_L^*(x)
```

In the last equality we make use of the above identity. This can be made more precise by expanding the exponential as a power series, inserting 1 = $`\sigma^{2} \sigma^{2}`$ between powers of $`\boldsymbol{\sigma}`$, using said identity, and resumming the series.

Under boosts,

```math
\sigma^{2}\psi_{L}^{'*}(x') = \sigma^{2}(e^{-\frac{1}{2}\boldsymbol{\beta}\cdot\boldsymbol{\sigma}})^{*}\psi_{L}^{*}(x) = \sigma^{2}e^{-\frac{1}{2}\boldsymbol{\beta}\cdot\boldsymbol{\sigma}^{*}}\sigma^{2}\sigma^{2}\psi_{L}^{*}(x) = e^{+\frac{1}{2}\boldsymbol{\beta}\cdot\boldsymbol{\sigma}^{*}}\sigma^{2}\psi_{L}^{*}(x)
```

Therefore, $`\sigma^{2} \psi_{L}^{*}`$ transforms like $`\psi_{R}`$.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(e) </span>From the observation in (d), construct a mass term using $`\psi_{L}`$ alone, which is both Lorentz invariant and real. This is called the Majorana mass term. Show that it is identically zero if $`\psi_{L}`$ consists of ordinary functions, while it is non-zero if $`\psi_{L}`$ are anticommuting variables.

</div>

Consider the mass term $`m\psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*}`$. This is Lorentz invariant, as we showed in (c) that $`\psi_{L}^{\dagger} \psi_{R}`$ is invariant, and in (d) that $`\sigma^{2} \psi_{L}^{*}`$ transforms in the same way as $`\psi_{R}`$. To make it real, we add its Hermitian conjugate, which must also be Lorentz invariant. Therefore, consider

```math
\mathcal{L}_{\chi m} = - \frac{1}{2} m\psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} - \frac{1}{2} ( m\psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} )^{*} = - \frac{m}{2} ( \psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} + \psi_{L}^{T} \sigma^{2} \psi_{L} )
```

To see whether this vanishes, we write the second term in components:

```math
\psi_{L}^{T} \sigma^{2} \psi_{L} = \psi_{La} ( \sigma^{2} )^{a}{}_{b} \psi_{L}^{b} = ( - 1 )^{\epsilon} \psi_{L}^{b} ( \sigma^{2} )^{a}{}_{b} \psi_{La} = - ( - 1 )^{\epsilon} \psi_{L}^{b} ( \sigma^{2} )_{b}{}^{a} \psi_{La} = - ( - 1 )^{\epsilon} \psi_{L}^{T} \sigma^{2} \psi_{L}
```

Here we introduce the notation $`( - 1 )^{\epsilon}`$, where $`\epsilon = 0`$ for regular functions, and $`\epsilon = - 1`$ for Grassmann functions. When $`\epsilon = 0`$ we see that the term is the negative of itself, and vanishes. The same holds for its Hermitian conjugate, thus the Lagrangian vanishes identically. If the field is Grassmann, we get no such constraint.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(f) </span>Now write down a Lorentz invariant full action using $`\psi_{L}`$ alone, including both kinetic and mass terms. Write down equations of motion.

<div align="right"><a href="pdf/mit8_323_s23_pset_09sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_09sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

</div>

Consider now the Lagrangian

```math
\mathcal{L} = i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} - \frac{m}{2} ( \psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} + \psi_{L}^{T} \sigma^{2} \psi_{L} )
```

Treating $`\psi_{L}`$ and $`\psi_{L}^{*}`$ as independent variables, the equations of motion are

```math
i\sigma^{\mu} \partial_{\mu} \psi_{L} - m\sigma^{2} \psi_{L}^{*} = 0
```

```math
- i\partial_{\mu} \psi_{L}^{\dagger} \bar{\sigma}^{\mu} - m\psi_{L}^{T} \sigma^{2} = 0
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(g) </span>Does the theory of part (f) have a conserved charge? Argue that such a theory can only describe

neutral particles.

</div>

The theory has the usual conserved charges corresponding to spacetime and Poincaré symmetry. However, there are no internal symmetries, as the mass term is not invariant under a U(1) rotation $`\psi \to e^{i\alpha} \psi`$. Therefore, there is no U(1) conserved charge, and particle number is not conserved. This cannot describe charged particles, as it would violate charge conservation.

<div align="right"><a href="pdf/mit8_323_s23_pset_09sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_09sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

<a id="question-4"></a>**Question 4: Majorana Fermions (10 points)**<br>
In the Majorana representation, $`\gamma^{\mu}`$ are real, and thus $`\psi`$ can be chosen to be real. Such a spinor is called a Majorana spinor. This has important physical consequences. Upon quantization, being real, a Majorana particle should not have an antiparticle (or equivalently, it is its own antiparticle).

We discussed in lecture that the concept of a Majorana spinor can be generalized to any representation of $`\gamma`$. If we can find a matrix $`B`$ satisfying

```math
B\gamma^{\mu} B^{- 1} = ( \gamma^{\mu} )^{*}
```

the Majorana condition is

```math
\psi^{*} = B\psi
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(a) </span>In lecture we showed that in the chiral representation we can choose $`B = \gamma^{2}`$. Solve the Majorana condition in the chiral representation. Show that in this representation a Majorana spinor $`\psi`$ can be expressed in terms of $`\psi_{L}`$ alone.

</div>

For $`B = \gamma^{2}`$, the Majorana condition in the chiral representation is

```math
B\psi = \begin{pmatrix} 0 & - i\sigma^{2} \\ i\sigma^{2} & 0 \end{pmatrix} \begin{pmatrix} \psi_{L} \\ \psi_{R} \end{pmatrix} = \begin{pmatrix} \psi_{L}^{*} \\ \psi_{R}^{*} \end{pmatrix} = \psi^{*}
```

This gives us $`\psi_{L}^{*} = - i\sigma^{2} \psi_{R}`$, and $`\psi_{R}^{*} = i\sigma^{2} \psi_{L}`$. Therefore $`\psi_{R} = - i ( \sigma^{2} )^{*} \psi_{L}^{*} = i\sigma^{2} \psi_{L}^{*}`$, and we can write $`\psi`$ in terms of purely $`\psi_{L}`$:

```math
\psi = \begin{pmatrix} \psi_{L} \\ i\sigma^{2} \psi_{L}^{*} \end{pmatrix}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(b) </span>Plug in the expression (in terms of $`\psi_{L}`$) for the Majorana spinor $`\psi`$ from (a) into the Dirac action. Show it reduces to the action in part 3(f).

</div>

The Dirac Lagrangian becomes:

```math
\mathcal{L} = - i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi = i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} + i\psi_{R}^{\dagger} \bar{\sigma}^{\mu} \partial_{\mu} \psi_{R} - m ( \psi_{L}^{\dagger} \psi_{R} + \psi_{R}^{\dagger} \psi_{L} )
```

```math
= i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} + i\psi_{L}^{T} \sigma^{2} \bar{\sigma}^{\mu} \sigma^{2} \partial_{\mu} \psi_{L}^{*} - im ( \psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} - \psi_{L}^{T} \sigma^{2} \psi_{L} )
```

To write this in a more familiar form we integrate the second term by parts and discarding the boundary contribution.

```math
i\psi_{L}^{T} \sigma^{2} \bar{\sigma}^{\mu} \sigma^{2} \partial_{\mu} \psi_{L}^{*} = - i ( \partial_{\mu} \psi_{L}^{T} ) \sigma^{2} \bar{\sigma}^{\mu} \sigma^{2} \psi_{L}^{*} = - i ( ( \partial_{\mu} \psi_{L}^{T} ) \sigma^{2} \bar{\sigma}^{\mu} \sigma^{2} \psi_{L}^{*} )^{T} = i\psi_{L}^{\dagger} ( \sigma^{2} \bar{\sigma}^{\mu} \sigma^{2} )^{T} \partial_{\mu} \psi_{L}
```

```math
= i\psi_{L}^{\dagger} ( \sigma^{2} \bar{\sigma}^{\mu} \sigma^{2} )^{*} \partial_{\mu} \psi_{L} = i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L}
```

In the third equality, we pick up a sign when we take the transpose because the fermionic fields anticommute. In the 4th equality we use the Hermiticity of the $`\sigma^{\mu}`$’s. In the last equality we use the relation from 3(d) that $`( \sigma^{2} \bar{\sigma}^{\mu} \sigma^{2} )^{*} = \sigma^{\mu}`$.

Therefore, the Lagrangian becomes:

```math
\mathcal{L} = 2 i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} - im ( \psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} - \psi_{L}^{T} \sigma^{2} \psi_{L} )
```

This is identical to the Majorana action from problem 3(f) with the field redefinition $`\psi_{L} \to \sqrt{2} e^{- i\pi / 4} \psi_{L}`$.


---

[← Problem Set 9](55-problem-set-9.md) · [Contents](00-contents.md) · [Problem Set 10 →](57-problem-set-10.md)
