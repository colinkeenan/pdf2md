[← Problem Set 6](49-problem-set-6.md) · [Contents](00-contents.md) · [Problem Set 7 →](51-problem-set-7.md)

---

# Problem Set 6 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_06sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-6-solutions"></a>8.323 Problem Set 6 Solutions

**March 21, 2023**

</div>

<a id="question-1"></a>**Question 1: Particle Production by an External Source, Continued (10 points)**<br>
Consider again Problem 2 of Problem Set 4. Introduce

```math
Z [ J ] = \int D\phi e^{i \int d^{4} x \mathcal{L}} , \quad Z_{0} = Z [ J = 0 ] = \int D\phi e^{i \int d^{4} x \mathcal{L}_{0}}
```

for the Lagrangian:

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} + J ( x ) \phi = \mathcal{L}_{0} + J ( x ) \phi
```

We can show that, with an appropriate $`i\epsilon`$ prescription,

```math
\langle 0 , + \infty | 0 . -\infty \rangle = \frac{Z [ J ]}{Z_{0}}
```

Use this to find the probability of no particle production

```math
P_{0} = |\langle 0 , + \infty | 0 , -\infty \rangle |^{2}
```

by directly evaluating the path integral. You should reproduce your answer in 2(h) of Problem Set 4. We compute:

```math
Z [ J ] = \int D\phi e^{i \int d^{4} x ( \mathcal{L}_{0} + J\phi )}
```

```math
= \int D\phi \exp \left[ - \frac{i}{2} \int đ^{4} p \left( \phi^{\dagger} ( p ) ( p^{2} + m^{2} - i\epsilon ) \phi ( p ) - J^{\dagger} ( p ) \phi ( p ) - J ( p ) \phi^{\dagger} ( p ) \right) \right]
```

```math
= Z_{0} \exp \left[ \frac{i}{2} \int đ^{4} p \frac{| J ( p ) |^{2}}{p^{2} + m^{2} - i\epsilon} \right]
```

In the last line, we complete the square and perform a linear shift of $`\phi , \phi^{\dagger}`$. Therefore,

```math
P_{0} = \left| \frac{Z [ J ]}{Z [ 0 ]} \right|^{2} = \exp \left[ i \int đ^{4} p | J ( p ) |^{2} \operatorname{Im} \frac{1}{p^{2} + m^{2} - i\epsilon} \right]
```

```math
= \exp \left[ - \pi \int đ^{4} p | J ( p ) |^{2} \delta ( p^{2} + m^{2} ) \right]
```

```math
= \exp \left[ - \pi \int đ^{4} p | J ( p ) |^{2} \frac{1}{2 \omega_{\mathbf{p}}} ( \delta ( p^{0} - \omega_{\mathbf{p}} ) + \delta ( p^{0} + \omega_{\mathbf{p}} ) ) \right]
```

```math
= \exp \left[ - \pi \int \frac{đ^{3} \mathbf{p}}{2 \pi} \left( | J ( \omega_{\mathbf{p}} , \mathbf{p} ) |^{2} + | J ( - \omega_{\mathbf{p}} , \mathbf{p} ) |^{2} \right) \right]
```

```math
= \exp \left[ - \int \frac{đ^{3} \mathbf{p}}{2 \omega_{\mathbf{p}}} | J ( p ) |^{2} \right] = e^{- \lambda}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_06sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

In the line 1, we use that $`a - a^{*} = 2 i \operatorname{Im} ( a )`$. In line 2, we use the identity

```math
\lim_{\epsilon \to 0^{+}} \frac{1}{x - i\epsilon} = \text{ PV } \left( \frac{1}{x} \right) + i\pi \delta ( x )
```

where PV is the Cauchy principal value. Line 3 uses the identity from Problem Set 1 that

```math
\delta ( p^{2} + m^{2} ) = \frac{1}{2 \omega_{\mathbf{p}}} ( \delta ( p^{0} - \omega_{\mathbf{p}} ) + \delta ( p^{0} + \omega_{\mathbf{p}} ) )
```

In line 4 we perform the $`p^{0}`$ integral. Finally, in line 5 we use the invariance of the $`\int đ`$<sup>3</sup>$`\mathbf{p}`$ under $`\mathbf{p} \to - \mathbf{p}`$, along with $`J ( - p ) = J^{*} ( p )`$ to show that the second term is equal to the first.

<div align="right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_06sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="question-2"></a>**Question 2: Connected Diagrams (30 points)**<br>
Consider the $`\lambda \phi^{4}`$ theory discussed in lecture, with interaction Hamiltonian

```math
H_{I} = \frac{\lambda}{4 !} \int d^{3} x\phi^{4} ( x )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>List all connected diagrams for

```math
\langle 0 | T \phi ( x_{1} ) \phi ( x_{2} ) e^{- i \int_{-\infty}^{\infty} dtH_{I}} | 0 \rangle
```

to order $`\mathcal{O} ( \lambda^{2} )`$, and give the symmetry factor for each diagram. For diagrams at orders $`\mathcal{O} ( \lambda^{0} )`$ and

![Figure 1 (p. 3)](images/mit8_323_s23_pset_06sol-fig-p003-1.svg)

_Figure 1 (p. 3)_

<sup>1</sup>

![Figure 2 (p. 3)](images/mit8_323_s23_pset_06sol-fig-p003-2.png)

_Figure 2 (p. 3)_

</div>

The symmetry factors for the order $`\lambda^{2}`$ diagrams are obtained as follows. $`D_{1}^{( 2 )}`$ receives a factor of 2 from each of the propagators starting and ending on the same point $`( x_{1} \text{ and } x_{2} ) . D_{2}^{( 2 )}`$ has one factor of 2 from the propagator starting and ending on the same point, and another factor of 2 from the 2 identical propagators connecting $`x_{1}`$ and $`x_{2} . D_{3}^{( 2 )}`$ has 3! from the 3 identical propagators connecting $`x_{1}`$ and $`x_{2}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_06sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a> <sup>(b) List all connected diagrams of the four-point function</sup>

```math
G_{4} ( x_{1} ,x_{2} ,x_{3} ,x_{4} ) = \lambda \Omega | T \phi ( x_{1} ) \phi ( x_{2} ) \phi ( x_{3} ) \phi ( x_{4} ) | \Omega \rangle
```

to order $`\mathcal{O} ( \lambda^{2} )`$, and choose 2 to write down their expressions in coordinate and momentum space. Here we take all momenta to be ingoing, and use the shorthand $`G_{F}^{0} ( x - y ) = : G_{x,y}^{0}`$.

![Figure 3 (p. 4)](images/mit8_323_s23_pset_06sol-fig-p004-1.svg)

_Figure 3 (p. 4)_

![Figure 4 (p. 4)](images/mit8_323_s23_pset_06sol-fig-p004-2.png)

_Figure 4 (p. 4)_

For the $`D_{i}^{( 2 )}`$ diagrams, the symmetry factor of 2 comes from the propagator starting and ending on the same internal vertex. For the $`D_{s,t,u}^{( 2 )}`$ diagrams, it comes from the 2 identical propagators connecting $`x_{1}`$ and $`x_{2}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_06sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

<a id="question-3"></a>**Question 3: Vacuum Diagrams (30 points)**<br>
For a $`\lambda \phi^{4}`$ theory, consider the quantity

```math
Z_{0} = \langle 0 | T e^{- i \int_{\infty}^{\infty} dtH_{I}} | 0 \rangle
```

where the expectation is evaluated in the free theorem. We also assume the free theory vacuum $`| 0 \rangle`$ is properly normalized, i.e. $`\langle 0 | 0 \rangle = 1`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Consider

```math
W_{0} = \log Z_{0}
```

Show that $`W_{0}`$ can be written in a form

```math
W_{0} = \text{ cst } - i\epsilon VT
```

where cst is a constant independent of the spacetime volume, $`\epsilon`$ is the energy difference between the full and free theories, and $`VT`$ is the total spacetime volume.

</div>

Method 1<br>
We can write the path-integral as a ratio of matrix elements:

```math
Z_{0} = \langle 0 | T e^{- i \int dtH_{I}} | 0 \rangle = \frac{\int D\phi e^{i ( S_{0} + S_{I} )}}{\int D\phi e^{iS_{0}}} = \frac{\langle \phi = 0 , \infty | \phi = 0 , -\infty \rangle_{\Omega}}{\langle \phi = 0 , \infty | \phi = 0 , -\infty \rangle_{0}}
```

We first compute the numerator by inserting complete sets of eigenstates of $`H`$, at very early and late times. We further take $`H \to H ( 1 - i\epsilon )`$ to make the expression convergent.

<!-- pdf2md:fix \langle \phi = 0 , \infty | \phi = 0 ,T/ 2 \rangle_{\Omega} = \lim_{T \to \infty} \sum_{n,m} \langle \phi = 0 , \infty | n,T/ 2 \rangle \langle n,T/ 2 | m, - T/ 2 \rangle \langle m, - T/ 2 | \phi = 0 , - T/ 2 \rangle_{\Omega} -->

```math
\langle \phi = 0 , \infty | \phi = 0 ,T/ 2 \rangle_{\Omega} = \lim_{T \to \infty} \sum_{n,m} \langle \phi = 0 , \infty | n,T/ 2 \rangle \langle n,T/ 2 | m, - T/ 2 \rangle \langle m, - T/ 2 | \phi = 0 , - T/ 2 \rangle_{\Omega}
```

```math
= \lim_{T \to \infty} \sum_{n,m} \langle \phi = 0 , \infty | n,T/ 2 \rangle e^{- iE_{m} ( 1 - i\epsilon ) T} \delta_{n,m} \langle m, - T/ 2 | \phi = 0 , - T/ 2 \rangle_{\Omega}
```

For very large $`T`$, the dominant contribution to this sum is that with lowest $`E_{m}`$, i.e. vacuum $`E_{\Omega}`$. Hence,

<!-- pdf2md:fix \langle \phi = 0 , \infty | \phi = 0 ,T/ 2 \rangle_{\Omega} = \lim_{T \to \infty} \Psi_{\Omega} [ \phi = 0 ] \Psi_{\Omega}^{*} [ \phi = 0 ] e^{- iE_{\Omega} T} -->

```math
\langle \phi = 0 , \infty | \phi = 0 ,T/ 2 \rangle_{\Omega} = \lim_{T \to \infty} \Psi_{\Omega} [ \phi = 0 ] \Psi_{\Omega}^{*} [ \phi = 0 ] e^{- iE_{\Omega} T}
```

where $`\Psi_{\Omega} [ \phi = 0 ]`$ measures the ground state overlap of the $`\phi = 0`$ state.

By the same procedure, we have

<!-- pdf2md:fix \langle \phi = 0 , \infty | \phi = 0 ,T/ 2 \rangle_{0} = \lim_{T \to \infty} \Psi_{0} [ \phi = 0 ] \Psi_{0}^{*} [ \phi = 0 ] e^{- iE_{0} T} -->

```math
\langle \phi = 0 , \infty | \phi = 0 ,T/ 2 \rangle_{0} = \lim_{T \to \infty} \Psi_{0} [ \phi = 0 ] \Psi_{0}^{*} [ \phi = 0 ] e^{- iE_{0} T}
```

Putting both pieces together, and using that for a perturbation $`E_{\Omega} - E_{0} \ll 1`$,

```math
W_{0} = \log Z_{0} = \log \frac{| \Psi_{\Omega} [ \phi = 0 ] |^{2} e^{- iE_{\Omega} T}}{| \Psi_{0} [ \phi = 0 ] |^{2} e^{- iE_{0} T}} \approx \text{ cst } - i ( E_{\Omega} - E_{0} ) T
```

This is of the desired form, where we identify $`\epsilon = ( E_{\Omega} - E_{0} ) /V`$. It is implied that $`T \to \infty`$.

Method 2<br>
Alternatively, we can compute this directly by expanding in eigenstates of the full Hamiltonian:

```math
Z_{0} = \langle 0 | T e^{- i \int dtH_{I}} | 0 \rangle = \lim_{T \to \infty} \langle 0 | e^{iH_{0} T} e^{- iHT} | 0 \rangle = \lim_{T \to \infty} e^{iE_{0} T} \langle 0 | e^{- iHT} | 0 \rangle
```

```math
= \lim_{T \to \infty} e^{iE_{0} T} \sum_{n} \langle 0 | e^{- iH ( 1 - i\epsilon ) T} | n \rangle \langle n | 0 \rangle = e^{i ( E_{0} - E_{\Omega} ) T} |\langle \Omega | 0 \rangle |^{2}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_06sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

As in Method 1, we take $`H \to H ( 1 - i\epsilon )`$ to make the expression convergent. For very large $`T`$, the dominant contribution to this sum is that with lowest $`E_{m}`$, i.e. the vacuum $`E_{\Omega}`$.

For a perturbation $`E_{\Omega} - E_{0} \ll 1`$, so we have

```math
W_{0} = \log Z_{0} \approx \log |\langle \Omega | 0 \rangle |^{2} - i ( E_{\Omega} - E_{0} ) T
```

Again, we identify $`\epsilon = ( E_{\Omega} - E_{0} ) /V`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>The Feynman diagrams in the perturbative expansion of $`Z_{0}`$ have no external lines, and are often called vacuum diagrams/bubbles. We thus say that $`Z_{0}`$ is obtained by summing over vacuum diagrams. Show that $`W_{0}`$ is the sum of connected vacuum diagrams.

</div>

Let $`\{ V_{i} \}`$ be the set of connected vacuum diagram contributions (including symmetry factors), and $`\{ \tilde{V}_{I} \rangle`$ be the set of all vacuum diagram contributions.

Then, a general diagram $`\tilde{V}_{I}`$ consists of $`n_{i}^{I} V_{i}`$ sub-diagrams, for each $`V_{i} \in \{ V_{i} \}`$. In particular, we have explicitly

```math
\tilde{V}_{I} = \frac{1}{S_{I}} \prod_{i} ( V_{i} )^{n_{i}^{I}} = \prod_{i} \frac{1}{n_{i}^{I} !} ( V_{i} )^{n_{i}^{I}}
```

Note that the expressions $`V_{i}`$ already contain symmetry factors with associated with exchanging internal elements of subdiagrams. Therefore, the symmetry factor $`S_{I}`$ above comes only from exchanging identical connected subdiagrams, of which there are $`n_{i}^{I}`$ of type $`V_{i}`$. Hence $`S_{I} = \prod_{i} n_{i}^{I} ! .`$

The full vacuum contribution comes from summing over all possible topologically distinct diagrams $`\tilde{V}_{I}`$. By the previous discussion, equivalently we may sum over all sets $`\{ n_{i} \}`$:

```math
Z_{0} = \sum_{\{ n_{i} \}} \tilde{V}_{I} = \sum_{\{ n_{i} \}} \prod_{i} \frac{1}{n_{i} !} ( V_{i} )^{n_{i}} = \prod_{i} \sum_{n_{i} = 0}^{\infty} \frac{1}{n_{i} !} ( V_{i} )^{n_{i}} = \prod_{i} e^{V_{i}} = e^{\sum_{i} V_{i}}
```

Since $`Z_{0} = e^{W_{0}}`$, we recover $`W_{0} = \sum_{i} V_{i}`$ as desired, the sum of all connected vacuum diagrams.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Write down the expression for $`\epsilon`$ to order $`\mathcal{O} ( \lambda^{2} )`$, in either coordinate or momentum space.

</div>

We first write down all the connected vacuum diagrams to order $`\mathcal{O} ( \lambda^{2} )`$, using $`\int d^{4} x = VT`$.

![Figure 5 (p. 6)](images/mit8_323_s23_pset_06sol-fig-p006-1.svg)

_Figure 5 (p. 6)_

<div align="right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset_06sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a>

![Figure 6 (p. 7)](images/mit8_323_s23_pset_06sol-fig-p007-1.png)

_Figure 6 (p. 7)_

The symmetry factor of $`V_{1}^{( 1 )}`$ has 2<sup>2</sup> from propagators starting and ending on the same vertex, and another factor of 2 permuting the loops. The symmetry factor of $`V_{2}^{( 2 )}`$ has 2<sup>2</sup> from propagators starting and ending on the same vertex, a factor of 2 permuting the identical vertices, and another factor of 2 due to the 2 identical propagators connecting the internal vertices. The symmetry factor of $`V_{2}^{( 2 )}`$ has a factor of 2 permuting the identical vertices, 4! from the 4 identical propagators connecting the internal vertices.

Hence, we have

```math
\epsilon = \frac{i}{VT} ( V_{1}^{( 1 )} + V_{2}^{( 2 )} + V_{3}^{( 2 )} ) + \mathcal{O} ( \lambda^{3} )
```

```math
= \frac{\lambda}{8} ( G_{F}^{0} ( 0 ) )^{2} - \frac{i\lambda^{2}}{1 6} ( G_{F}^{0} ( 0 ) )^{2} \int d^{4} x ( G_{F}^{0} ( x ) )^{2} - \frac{i\lambda^{2}}{4 8} \int d^{4} x ( G_{F}^{0} ( x ) )^{4} + \mathcal{O} ( \lambda^{3} )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/mit8_323_s23_pset_06sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a>

<a id="question-4"></a>**Question 4: General** $`n`$**-point Function (10 points)**<br>
Prove that in evaluating the $`n`$-point function $`G_{n} ( x_{1} ,\dots x_{n} )`$, diagrams that contain factor(s) of vacuum diagrams all cancel. That is, $`G_{n}`$ is obtained by summing over diagrams without any vacuum diagram factors. This stateement is true for any $`H_{I}`$, but it is enough to prove for the $`\lambda \phi^{4}`$ theory.

Method 1<br>
We start with the expression

```math
G_{n} ( x_{1} ,\dots ,x_{n} ) = \frac{\langle 0 | T \phi ( x_{1} ) \cdots \phi ( x_{n} ) e^{- i \int dtH_{I}} | 0 \rangle}{\langle 0 | T e^{- i \int dtH_{I}} | 0 \rangle}
```

The numerator can be expanded as:

```math
\langle 0 | T \phi ( x_{1} ) \cdots \phi ( x_{n} ) e^{- i \int dtH_{I}} | 0 \rangle = \sum_{m = 0}^{\infty} \frac{1}{m !} \left\langle T \phi ( x_{1} ) \cdots \phi ( x_{n} ) \left( i \int d^{4} xL_{I} \right)^{m} \right\rangle
```

Observe that bubble diagrams must come from contractions between the $`L_{I}`$’s themselves. We define $`\langle \cdots \rangle_{n . b .}`$ to be the contribution to a contraction from non-bubble diagrams. We can thus write the numerator as:

```math
\sum_{m = 0}^{\infty} \frac{1}{m !} \sum_{k = 0}^{m} \frac{m !}{k ! ( m - k ) !} \left\langle T \phi ( x_{1} ) \cdots \phi ( x_{n} ) \left( i \int d^{4} xL_{I} \right)^{m - k} \right\rangle_{n . b .} \left\langle \left( i \int d^{4} xL_{I} \right)^{k} \right\rangle
```

```math
= \sum_{k = 0}^{\infty} \sum_{m = k}^{\infty} \frac{1}{k ! ( m - k ) !} \left\langle T \phi ( x_{1} ) \cdots \phi ( x_{n} ) \left( i \int d^{4} xL_{I} \right)^{m - k} \right\rangle_{n . b .} \left\langle \left( i \int d^{4} xL_{I} \right)^{k} \right\rangle
```

```math
= \sum_{k = 0}^{\infty} \sum_{m = 0}^{\infty} \frac{1}{k ! m !} \left\langle T \phi ( x_{1} ) \cdots \phi ( x_{n} ) \left( i \int d^{4} xL_{I} \right)^{m} \right\rangle_{n . b .} \left\langle \left( i \int d^{4} xL_{I} \right)^{k} \right\rangle
```

```math
= \sum_{k = 0}^{\infty} \frac{1}{k !} \left\langle \left( i \int d^{4} xL_{I} \right)^{k} \right\rangle \times \sum_{m = 0}^{\infty} \frac{1}{m !} \left\langle T \phi ( x_{1} ) \cdots \phi ( x_{n} ) \left( i \int d^{4} xL_{I} \right)^{m} \right\rangle_{n . b .}
```

In lines 2 and 3, all we have done is changing the summation indices (discrete change of variables). This allows us to factor out the vacuum contribution, which we do in line 4. The first factor is precisely the denominator of the Gell-Mann Low formula, thus

```math
G_{n} ( x_{1} ,\dots x_{n} ) = \left\langle T \phi ( x_{1} ) \cdots \phi ( x_{n} ) \left( i \int d^{4} xL_{I} \right)^{m} \right\rangle_{n . b .}
```

That is, the $`n`$-point function is obtained by summing over diagrams without any vacuum bubbles, as desired.

Method 2<br>
Again, we start with the Gell-Mann Low formula. The idea is to factor the numerator into a sum of diagrams with no vacuum bubbles, times a factor containing all the vacuum-bubble dependence.

Let $`\{ V_{i} \}`$ represent the connected vacuum diagram contributions (including symmetry factors), as in Problem 3(b). Further, let $`\{ D_{i} \}`$ represent diagrams (including symmetry factors) contributing to the numerator in the Gell-Mann Low formula, that contain no vacuum bubbles.

For any diagram $`D_{i}`$, the sum of all diagrams contributing to the numerator which contain $`D_{i}`$ as a subdiagram is precisely $`D_{i} \prod_{j} V^{j}`$. This follows from the argument in 3(a), and that all symmetry factors<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset_06sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p9" href="pdf/mit8_323_s23_pset_06sol.pdf#page=9" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a></span> are accounted for–there are no additional symmetry factors between the $`D_{i}`$ and $`V_{j}`$’s. Furthermore, every contribution to the numerator must contain some $`D_{i}`$ as a sub-diagram, therefore the numerator is

```math
\langle 0 | T \phi ( x_{1} ) \cdots \phi ( x_{n} ) e^{- i \int dtH_{I}} | 0 \rangle = \sum_{i} \prod_{j} e^{V_{j}} D_{i} = Z_{0} \sum_{i} D_{i}
```

where in the second equality we use from Problem 3(b) that $`Z_{0} = \prod_{i} e^{V_{i}}`$. Therefore,

```math
G_{n} ( x_{1} ,\dots ,x_{n} ) = \frac{Z_{0} \sum_{i} D_{i}}{Z_{0}} = \sum_{i} D_{i}
```


---

[← Problem Set 6](49-problem-set-6.md) · [Contents](00-contents.md) · [Problem Set 7 →](51-problem-set-7.md)
