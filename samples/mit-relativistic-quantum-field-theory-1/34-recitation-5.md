[← Recitation 4](33-recitation-4.md) · [Contents](00-contents.md) · [Recitation 6 →](35-recitation-6.md)

---

# Recitation 5

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec05.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-5"></a>Recitation 5

**Wentao Cui**

**March 17, 2023**

</div>

<a id="01-path-integrals-in-qft"></a>

## 1 Path Integrals in QFT

### <a id="s-1-1-bridge-to-infnite-degrees-of-freedom"></a>1.1 Bridge: to Infnite Degrees of Freedom

As we’ve discussed, the path-integral formulation of QFT is tantamount to Gaussian integrals with a infnite number of degrees of freedom. It is thus important to discuss how calculus and linear algebra change when we go from a fnite number of degrees of freedom to an infnite number, often in a continuous domain. In this section we establish a dictionary between them.

<a id="degrees-of-freedom"></a>Degrees of freedom:

- Finite vector $`\to`$ continuous function, i.e. $`\phi_{i} \to \phi ( x )`$<br>
  When working with Gaussians, we had degrees of freedom $`\phi_{i}`$. For $`i`$ continuous, like a space or a time, this becomes a function $`\phi ( x )`$. For our QFT purposes this will be a feld depending on space and time. Often we might want both continuous and discrete labels, such as a vector feld $`A_{i} ( x )`$. One can also view QM as a 0 + 1-dimensional QFT. Here the degree of freedom is time, and the ‘felds’ are the positions $`X_{i}`$.

<a id="basic-operations"></a>Basic operations:

- Sums $`\to`$ integrals, i.e. $`{}_{i} \to \int dx`$

  ```math
  \sum
  ```

- Functions $`\to`$ functionals, i.e. $`f ( \phi_{i} ) \to F [ \phi ( x ) ]`$<br>
  The functionals of our interest include things like the action or Lagrangian. Generally they will be an integral of some function of $`\phi ( x )`$, and can also be functions of other points $`x^{\prime}`$:

  ```math
  F [ \phi ( x ) ] = \int dxf ( \phi ( x ) ) , \quad H_{x^{\prime}} [ \phi ( x ) ] = \int_{\mathbb{R}} dxh ( x, x^{\prime} ) \phi ( x )
  ```

<a id="calculus"></a>Calculus:

- (Partial) derivatives $`\to`$ functional derivatives, i.e. $`\frac{\partial}{\partial \phi_{i}} \to \frac{\delta}{\delta \phi ( x )}`$

  A normal derivative measures how much a function changes with respect to a fnite degree of freedom. A functional derivative measures how much a functional changes with respect to a function (infnite degree of freedom). This can be made explicit for some $`F [ \phi ( x ) ]`$ by perturbing by some test function $`\eta ( x )`$, and seeing how much $`F`$ varies:

  ```math
  \Delta F [ \phi ( x ) ,\eta ( x ) ] = \lim_{\epsilon \to 0} \frac{F [ \phi ( x ) + \epsilon \eta ( x ) ] - F [ \phi ( x ) ]}{\epsilon} = \int dx\eta ( x ) \frac{\delta F}{\delta \phi ( x )}
  ```

  It is instructive to compare this to a directional derivative, which we have for discrete $`\phi_{i}`$, where we have some vector-perturbation $`n_{i}`$.

  ```math
  \Delta f ( x_{i} ,n_{i} ) = \lim_{\epsilon \to 0} \frac{f ( x_{i} + \epsilon n_{i} ) - f ( x_{i} )}{\epsilon} = \sum_{i} n_{i} \frac{\partial f}{\partial x_{i}}
  ```

  <div align="right"><a href="pdf/mit8_323_s23_rec05.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
  <hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
  <a id="p2" href="pdf/mit8_323_s23_rec05.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

  We recover the partial derivative in the $`j`$-direction for $`n_{i} = \delta_{ij}`$, and similarly we recover the functional derivative in the $`x_{0}`$-th direction for $`\eta ( x ) = \delta ( x - x_{0} )`$. This measures the change in $`F`$ when we add a small perturbation at $`x_{0}`$. [DRAW FIGURE]

- Integrals $`\to`$ path integrals, i.e. $`\int \prod_{i} d\phi_{i} \to \int D\phi ( x )`$<br>
  This is more intuitive. One has infnite degrees of freedom, so we have to integrate over each. One can think of integrating over the values of a feld each each point in spacetime.

<a id="linear-algebra"></a>Linear algebra:

- Matrices $`\to`$ operators, i.e. $`A_{ij} \to K ( x, x^{\prime} )`$<br>
  This should be familiar from quantum mechanics. A matrix is just a fnite dimensional operator. In the continuous case the vector space on which the operator acts is infnite-dimensional and each index becomes a continuous variable.<br>
  The identity operator $`𝟙_{ij}`$ becomes the Dirac-delta, $`\delta ( x - x^{\prime} )`$. We can also have diferential operators like $`\partial_{x}`$, which don’t have a relevant fnite analog (it would look something like $`\Delta \phi_{i} = \phi_{i} - \phi_{i - 1}`$, which generically does not have any meaning).

- <a id="matrix-products"></a>Matrix products: $`\to`$ operator products, i.e. $`A_{ij} B_{jk} \phi_{k} \to \int dx^{\prime} dx^{\prime \prime} A ( x, x^{\prime} ) B ( x^{\prime} ,x^{\prime \prime} ) \phi ( x^{\prime \prime} )`$ Index sums become integrals. We can confrm that the Dirac-delta is the identity, since

  ```math
  \int dx^{\prime} A ( x, x^{\prime} ) \delta ( x - x^{\prime \prime} ) = A ( x, x^{\prime \prime} )
  ```

- Matrix inverses $`\to`$ Green’s functions, i.e. $`A_{ij}^{- 1} \to G_{K} ( x, x^{\prime} )`$<br>
  The matrix inverse is defned as the operator that, when multiplied with the original operator, yields the identity:

  ```math
  \sum_{j} A_{ij} A_{jk}^{- 1} = \delta_{ik}
  ```

  Using the above we take the continuous analog:

  ```math
  \int dx^{\prime} K ( x, x^{\prime} ) K^{- 1} ( x^{\prime} ,x^{\prime \prime} ) = \delta ( x - x^{\prime \prime} )
  ```

  We recognize this as the Green’s function for the operator $`K`$. For instance for the Klein-Gordon operator we have

  ```math
  \int dx^{\prime} \delta^{( 4 )} ( x - x^{\prime} ) ( - \partial_{x^{\prime}}^{2} + m^{2} ) G ( x^{\prime} ,x^{\prime \prime} ) = \delta^{( 4 )} ( x - x^{\prime \prime} ) \quad \Longleftrightarrow \quad ( - \partial_{x}^{2} + m^{2} ) G ( x, x^{\prime \prime} ) = \delta^{( 4 )} ( x - x^{\prime \prime} )
  ```

- <a id="eigendecompositions"></a>Eigendecompositions:<br>
  These are defned in the same way

  ```math
  \sum_{i} A_{ij} v_{j} - \lambda v_{j} \to \int dx^{\prime} K ( x, x^{\prime} ) f ( x^{\prime} ) = \lambda f ( x )
  ```

  While the eigenvalues stay numbers, eigenvectors now become functions. This should be familiar from quantum mechanics: the eigenvectors of the derivative operator $`K ( x, x^{\prime} ) = \delta ( x - x^{\prime} ) \tfrac{d}{dx}`$ are just the exponential functions $`e^{\lambda x}`$ with eigenvalues $`\lambda \in \mathbb{R}`$:

  ```math
  \int dx^{\prime} \delta ( x - x^{\prime} ) \frac{d}{dx} e^{\lambda x^{\prime}} = \frac{d}{dx} e^{\lambda x} = \lambda e^{\lambda x}
  ```

- Determinants and traces:<br>
  These are defned as usual: as the sum/product of the operator’s eigenvalues. In the continuous case, we will have an infnite sum (i.e. integral) or product. Often these will be infnite, but taking ratios of determinants or traces of operators gives something fnite.

<div align="right"><a href="pdf/mit8_323_s23_rec05.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_rec05.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a> <sup>1.2 Path-Integrals for Free Theories</sup>

<a id="note"></a>Note: for this section I would recommend opening the notes from the previous recitation and compare this to what I’ll be doing today. You will see that the procedure is almost identical.

**1.2.1 The Distribution**

All the hard work is behind us. We can use the same techniques we had for computing correlators of fnite Gaussian integrals to path-integrals. In particular, the Wick contractions we saw last week will give rise to Feynman diagrams.

The path-integral for a feld theory in $`n`$ dimensions is based on the following distribution:

```math
p [ \phi ( x ) ] = \frac{1}{Z_{0}} e^{iS [ \phi ]} , \quad \phi \in \mathbb{R}^{1 ,n - 1}
```

where we defne the partition function $`Z_{0}`$, for now thought of as a normalization constant

```math
\mathcal{Z}_{0} = \int D [ \phi ( x ) ] e^{iS [ \phi ( x ) ]}
```

By free feld theory, we mean that the action is quadratic:

```math
iS = \int d^4x \left[ \frac{i}{2} (-\partial_\mu \phi \partial^\mu \phi - m^2 \phi^2) \right] = \frac{1}{2} \int d^4x \phi (\partial^2 - m^2) \phi
```

```math
= \frac{i}{2} \int d^{4} xd^{4} y\phi ( y ) \left[ \delta^{( 4 )} ( x - y ) ( \partial_{x}^{2} - m^{2} ) \right] \phi ( x )
```

```math
= \frac{i}{2} \int đ^{4} p đ^{4} q\phi ( q ) \left[ ( 2 \pi )^{4} \delta^{( 4 )} ( p - q ) ( - p^{2} - m^{2} ) \right] \phi ( p )
```

```math
= - \frac{1}{2} \int đ^{4} p đ^{4} q\phi ( q ) K ( q, p ) \phi ( p ) , \quad K ( q, p ) = i ( 2 \pi )^{4} \delta^{( 4 )} ( p - q ) ( p^{2} + m^{2} )
```

In the last line I write this in momentum space. This looks almost identical to a fnite Gaussian integral, where instead of $`\phi_{i} A_{ij} \phi_{j}`$ we have $`\phi ( p ) K ( p, q ) \phi ( q )`$. In momentum space $`K`$ is particularly simple, with no derivatives. Note that the $`\delta^{( 4 )} ( p - q )`$ makes this operator diagonal: we have no mixing between $`\phi ( p )`$ and $`\phi ( q )`$ unless $`p = q`$. If you made me write this as a fnite dimensional operator, it would morally be

```math
A_{jk} = i ( k^{2} + m^{2} ) \delta_{jk} = i \text{ diag } ( \cdots , 4 + m^{2} , 1 + m^{2} ,m^{2} , 1 + m^{2} , 4 + m^{2} , \cdots )
```

This way of viewing makes the Green’s function, or matrix inverse, particularly clear. Proceeding with the matrix analogy, the inverse is

```math
A_{jk}^{- 1} = \frac{- i}{k^{2} + m^{2}} \delta_{jk} = \text{ diag } \left( \cdots , \frac{- i}{4 + m^{2}} , \frac{- i}{1 + m^{2}} , \frac{- i}{m^{2}} , \frac{- i}{1 + m^{2}} , \frac{- i}{4 + m^{2}} , \cdots \right)
```

We thus can immediately write down the Green’s function,

```math
G ( q, p ) = \delta ( p - q ) \frac{- i}{p^{2} + m^{2}}
```

**1.2.2 Correlators**

We seek to compute correlation functions of operators with respect to this ‘probability distribution’:

```math
G_{n} : = \langle 0 | T \hat{\phi} ( x_{n} ) \cdots \hat{\phi} ( x_{1} ) | 0 \rangle = \frac{1}{Z_{0}} \int D\phi e^{iS [ \phi ]} \phi ( x_{n} ) \cdots \phi ( x_{1} )
```

<div align="right"><a href="pdf/mit8_323_s23_rec05.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_rec05.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

Note that on the left, $`\hat{\phi}`$’s are operators acting on a Hilbert space, while on the right the $`\phi`$’s are functions. These correlators give us information about fuctuations of the feld around the vacuum state.

To compute these objects we introduce the generating functional

```math
Z [ J ] = \int D\phi \exp \left[ \frac{i}{2} \int đ^{4} p đ^{4} q\phi ( q ) K ( q, p ) \phi ( p ) + i \int đ^{4} pJ ( p ) \phi ( p ) \right]
```

```math
= \frac{C}{\sqrt{\det K}} \exp \left[ \frac{i}{2} \int đ^{4} p đ^{4} qJ ( q ) K^{- 1} ( q, p ) J ( p ) \right]
```

In the last line we have completed the square to perform the functional integral. This technique is almost identical to what we did for matrices. The factor of $`C`$ is the product of all the $`2 \pi`$ factors which follow from the Gaussian integral.

From last week’s discussion we can immediately write down the formula for computing correlators:

<!-- pdf2md:fix \langle \phi ( p_{n} ) \cdots \phi ( p_{1} ) \rangle = \frac{1}{Z ( 0 )} \left( - i \frac{\partial}{\partial J ( p_{n} )} \right) \cdots \left( - i \frac{\partial}{\partial J ( p_{1} )} \right)_{J = 0} Z ( J ) -->

```math
\langle \phi ( p_{n} ) \cdots \phi ( p_{1} ) \rangle = \frac{1}{Z ( 0 )} \left( - i \frac{\partial}{\partial J ( p_{n} )} \right) \cdots \left( - i \frac{\partial}{\partial J ( p_{1} )} \right) \Big|_{J = 0} Z ( J )
```
<!-- mdBun:improved by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The PDF prints no bar of “taken at” before the small condition here; it is put in (this improves on the PDF).

```math
= \sum_{\text{ Wick }} K^{- 1} ( p_{a} ,p_{b} ) \cdots K^{- 1} ( p_{c} ,p_{d} )
```

In the frst line we have obligatory factors of $`- i`$ for each derivative due to our convention to have an $`i`$ in front of $`J ( p )`$ in the integral. In the last line, we sum over all Wick contractions of $`\{ p_{1} ,p_{2} ,\dots ,p_{n} \}`$, best thought of as indices in parallel with the matrix case. If at any point you get confused about this, I suggest rephrasing your question in terms of Gaussian integrals. Note that here I work in momentum space, where $`K^{- 1}`$ is particularly simple, acting without derivatives. This is what is conventionally done in QFT. If you insisted I work in position space, the same process goes through, the only diference being the form of $`K^{- 1} ( y, x )`$ compared to $`K^{- 1} ( q, p )`$. To go back to position space, you can also just take the Fourier transform of the correlation function with respect to each of the momenta.

Most important is the 2-point function, for which there is a single Wick contraction to consider. We collect all our results:

```math
\begin{aligned} K^{- 1} ( q, p ) &= G_{F} ( q, p ) = \langle 0 | T \phi ( q ) \phi ( p ) | 0 \rangle = \frac{- i}{p^{2} + m^{2} - i\epsilon} \delta ( p - q ) \\ K^{- 1} ( x, y ) &= G_{F} ( x, y ) = \langle 0 | T \phi ( x ) \phi ( y ) | 0 \rangle = \int đ^{4} k \frac{- i}{k^{2} + m^{2} - i\epsilon} e^{ik \cdot ( x - y )} \end{aligned}
```

That is, the inverse of the kinetic term, the Feynman Green’s function, and the 2-point correlator are all identical. We call this object the propagator.

<a id="example"></a>Example: let us compute the 4-point function of a free scalar theory. We can copy the Wick contractions almost verbatim from last week’s example:

```math
\langle \phi ( x_{1} ) \phi ( x_{2} ) \phi ( x_{3} ) \phi ( x_{4} ) \rangle = \langle \phi ( x_{1} ) \phi ( x_{2} ) \phi ( x_{3} ) \phi ( x_{4} ) \rangle + \langle \phi ( x_{1} ) \phi ( x_{2} ) \phi ( x_{3} ) \phi ( x_{4} ) \rangle + \langle \phi ( x_{1} ) \phi ( x_{2} ) \phi ( x_{3} ) \phi ( x_{4} ) \rangle
```

```math
= K^{- 1} ( x_{1} ,x_{2} ) K^{- 1} ( x_{3} ,x_{4} ) + K^{- 1} ( x_{1} ,x_{3} ) K^{- 1} ( x_{2} ,x_{4} ) + K^{- 1} ( x_{1} ,x_{4} ) K^{- 1} ( x_{2} ,x_{3} )
```

[DRAW DIAGRAMMATICALLY]

<a id="02-interactions-and-the-feynman-calculus"></a>

## 2 Interactions and The Feynman Calculus

### <a id="s-2-1-adding-interactions"></a>2.1 Adding Interactions

Everything we have done is for a free theory, where we have only a quadratic term in our feld $`\phi`$. Free theories lead to Gaussian path-integrals, which is one of the very few cases where we can perform the<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_rec05.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p5" href="pdf/mit8_323_s23_rec05.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></span> path-integral explicitly. We saw this above. Adding interactions will lead to 2 major difculties:

- More complicated Lagrangians. Generically, an action will have cubic and higher-order terms, such as a $`\phi^{4}`$ theory:

  ```math
  \mathcal{L} = - \partial_{\mu} \phi \partial^{\mu} \phi - m^{2} \phi^{2} + \lambda \phi^{4}
  ```

  For generic cases like this, we can only compute the path-integral perturbatively, expanding around a free theory assuming small $`\lambda`$. The convergence of this series is a tricky business.

- A diferent vacuum. We denote the vacuum of a free theory by $`| 0 \rangle`$, and the interacting theory by $`| \Omega \rangle`$. These are diferent states: adding terms to the Lagrangian changes the vacuum. Since free theories are exactly solvable, we understand $`| 0 \rangle`$ much better than $`| \Omega \rangle`$. Perturbation theory will allow us to understand fuctuations about $`| \Omega \rangle`$ in terms of those about $`| 0 \rangle`$.

Now we turn to the evaluation of the correlator of an interacting theory:

```math
G_{n} : = \langle \Omega | T \phi ( x_{1} ) \cdots \phi ( x_{n} ) | \Omega \rangle
```

We will do this in perturbation theory, in principle to an arbitrary order. Again the key ingredient will be Wick’s theorem. Nothing about what we do is unique to feld theories: the same process holds for matrix theories, if we add higher order terms to our Gaussian integrals.

To do this, we split our action into a free and interaction piece:

```math
S = S_{0} + S_{I} , \quad S_{0} = \int d^{4} x \left( - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} \right)
```

From class, we have the central ‘magic formula’ of Gell-Mann and Low which relates correlators about the interaction vacuum to those about the free vacuum:

```math
G_{n} = \frac{\langle 0 | T \phi ( x_{1} ) \cdots \phi ( x_{n} ) e^{iS_{I}} | 0 \rangle}{\langle 0 | T e^{iS_{I}} | 0 \rangle} , \quad S_{I} = - \int dtH_{I}
```

Perturbation theory, then, is the process of expanding the $`e^{iS_{I}}`$ exponential to a given order and computing correlators. By now, you know 2 methods to compute these correlators, which give us 2 ways of doing perturbation theory. They amount to doing the same thing, which are Wick contractions.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Hamiltonian framework: using the free-feld expansions of $`\phi`$ into creation and annihilation operators

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Path-integral framework: view these as correlators of a Gaussian density, and perform the Gaussian integrals explicitly.

</div>

This formula contains all the physics, and is something all of you should remember. The rest is just combinatorics, and will be handled in the next recitation.


---

[← Recitation 4](33-recitation-4.md) · [Contents](00-contents.md) · [Recitation 6 →](35-recitation-6.md)
