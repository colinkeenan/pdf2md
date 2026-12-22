[← Recitation 2](31-recitation-2.md) · [Contents](00-contents.md) · [Recitation 4 →](33-recitation-4.md)

---

# Recitation 3

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec03.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-3"></a>Recitation 3

**Wentao Cui**

**February 24, 2023**

</div>

## <a id="s-1-contour-integration"></a>1 Contour Integration

<a id="01-1-1-the-residue-theorem"></a>

## 1.1 The Residue Theorem

It’s commonly said in math that the shortest path between 2 points in the real domain passes through the complex plane. One such path is contour integration, a powerful technique using the tools of complex analysis that can be applied to evaluate difcult real integrals. It has incredible importance in QFT for reasons I’ll discuss, so I’d like to start by reviewing it.

<a id="simple-poles"></a>**Simple Poles**<br>
First, consider a function $`f`$, holomorphic in some region $`D \subset C`$ with $`C = \partial D`$. **Draw fgure.** Then Cauchy’s integral theorem tells us that

```math
\oint_{C} dzf ( z ) = 0
```

This is a corollary of Green’s theorem in the plane, combined with the Cauchy-Riemann equations.

We take something more interesting, take $`g ( z ) = \frac{f ( z )}{z - z_{0}}`$, where $`f ( z )`$ is holomorphic. There are 2 cases. 1. $`z_{0} \not \in D`$. Then $`g`$ is holomorphic on $`D`$, so by Cauchy’s theorem above the integral vanishes<br>
2. $`z_{0} \in D`$. **Draw fgure.** By Cauchy the integral only picks up a contribution at the pole. Here

the numerator is regular, and we can compute the integral of the denominator using the curve $`z ( t ) = z_{0} + \epsilon e^{it}`$. We then have

```math
\oint_{C} \frac{f ( z )}{z - z_{0}} = 2 \pi if ( z_{0} ) = : 2 \pi i \text{ Res }_{g} ( z_{0} )
```

The story is very similar if there are many poles in $`D`$: we can split up the domain of integration and evaluate each pole using the technique above. **Draw fgure.** For instance,

```math
h ( z ) : = \frac{f ( z )}{( z - z_{0} ) \cdots ( z - z_{n} )} = \frac{1}{z - z_{0}} \frac{f ( z )}{( z - z_{1} ) \cdots ( z - z_{n} )} = \frac{1}{z - z_{0}} \text{ Res }_{h} ( z_{0} ) = \frac{1}{z - z_{k}} \text{ Res }_{h} ( z_{k} )
```

```math
\oint_{C} dzh ( z ) = 2 \pi i \sum_{k} \text{ Res }_{h} ( z_{k} )
```

The way to intuitively understand the residue of a function at some point $`z_{i}`$ is what you get when you block out the pole at $`z_{i}`$, and evaluate the rest of the function there.

**Higher Order Poles**<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_rec03.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="01-1-1-the-residue-theorem--p2" href="pdf/mit8_323_s23_rec03.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></span> Technically this is only true for simple poles; for higher order poles (e.g. $`1 / ( z - z_{0} )^{2}`$), the story is a bit more complicated. For an $`n`$th-order pole, one has the formula

```math
\text{ Res } ( f, z_{0} ) = \frac{1}{( n - 1 ) !} \lim_{z \to z_{0}} \frac{d^{n - 1}}{dz^{n - 1}} ( ( z - z_{0} )^{n} f ( z ) )
```

For simple poles $`n = 1`$ this gives what we expect,

```math
\text{ Res } ( f, z_{0} ) = \lim_{z \to z_{0}} ( z - z_{0} ) f ( z )
```

What does this mean? One can expand a function $`f`$ in terms of a Laurent series about a pole of order $`n`$. This is just a Taylor series with negative exponents, to account for the singular structure.

```math
f ( z ) = \sum_{k \geq - n} \frac{a_{k}}{( z - z_{0} )^{n}}
```

Then, the residue of $`f`$ is the coefcient of the $`( z - z_{0} )^{- 1}`$ term–again, it’s what happens when you block out the pole at $`z_{i}`$. One can now make sense of this formula. Say $`f`$ has a pole of order $`n`$–how do we isolate the $`- 1`$ term of the Laurent series when there are terms more singular? There is a trick: multiply the series by $`( z - z_{0} )^{n}`$, so we have no more singularities. Then, diferentiate the regular series $`n - 1`$ times so that terms corresponding to higher singular behavior vanish. The constant term is now just the coefcient of the $`- 1`$ coefcient (with some combinatorial factor). Finally, one evaluates at $`z = z_{0}`$ to kill of every other regular term, isolating $`a_{- 1}`$.

Usually you will only have to work with simple poles, but this formula is good to know.

Now, we can state the residue theorem in its full generality. Let $`h ( z )`$ be some function, analytic except at a discrete collection of poles. Pick some closed curve $`C`$ bounding a region $`D`$. One has

```math
\oint_{C} dzh ( z ) = 2 \pi i \sum_{z_{j} \in D} \text{ Res }_{h} ( z_{j} )
```

<a id="02-1-2-applications"></a>

## 1.2 Applications

<a id="example-1"></a>**Example 1**<br>
Let’s do an example. Consider the following real integral. The trick is to write this as a complex integral.

```math
I = \int_{\mathbb{R}} \frac{e^{ix}}{x^{2} + 1} = \int_{\mathbb{R}} dx \frac{e^{ix}}{( x + i ) ( x - i )}
```

This has poles at $`x = \pm i`$, with residues $`\pm e^{1} / 2 i`$.

We want to use the residue theorem. However, right now we can’t because this requires a closed path of integration. There is a trick to get it of this form, known as closing the contour.

- We consider the semicircle of radius $`R \gg 1`$ in the upper half plane, going counterclockwise, $`C = L_{R} \cup C_{R}`$. **Draw fgure.** By the residue theorem,

  ```math
  \oint_{L_{R} \cup C_{R}} dz \frac{e^{iz}}{z^{2} + 1} = 2 \pi i \text{ Res } ( i ) = \frac{\pi}{e}
  ```

- We now take $`R \to \infty`$:

  ```math
  \lim_{R \to \infty} \oint_{L_{R} \cup C_{R}} dz \frac{e^{iz}}{z^{2} + 1} = \oint_{\mathbb{R}} dzf ( z ) + \lim_{R \to \infty} \int_{C_{R}} dzf ( z ) = \frac{\pi}{e}
  ```

  <div align="right"><a href="pdf/mit8_323_s23_rec03.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
  <hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
  <a id="p3" href="pdf/mit8_323_s23_rec03.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

  This is almost what we want, but the presence of this second term is annoying. Let’s study it. for $`f ( z ) = e^{ix} / ( x^{2} + 1 ) ,`$ the integrand is exponentially suppressed along this contour, and vanishes:

  ```math
  \lim_{R \to \infty} \int_{C_{R}} dzf ( z ) \sim \lim_{R \to \infty} ( \pi R ) \frac{e^{- R}}{R^{2}} = 0
  ```

  This is why we closed the contour upwards: if we closed in the other direction, the integrand would have been exponentially amplifed, making our method useless.

We have recovered $`I = \pi /e`$.

We can summarize this 3-step procedure for integrals $`\int \mathbb{R}`$. First, identify the poles and residues. Next, identify if closing upwards or downwards will give a vanishing contribution. Lastly, close in this direction and use the residue theorem.

<a id="example-2"></a>**Example 2**<br>
Now let’s do an integral in QFT which is extremely important:

```math
\Pi ( x - y ) = i \int đ^{4} p \frac{e^{ip \cdot ( x - y )}}{p^{2} + m^{2} - i\epsilon}
```

Here $`\epsilon > 0`$ is a generic, arbitrarily small number. In particular, we’ll see why this $`i\epsilon`$ is so important in QFT. Let’s look for the poles of the integrand. We have

```math
p^{2} + m^{2} - i\epsilon = - ( p^{0} )^{2} + \mathbf{p}^{2} - i\epsilon = - ( p^{0} )^{2} + \omega_{\mathbf{p}}^{2} - i\epsilon = ( p^{0} + \omega_{\mathbf{p}} - i\epsilon ) ( - p^{0} + \omega_{\mathbf{p}} - i\epsilon ) = 0
```

Where in the last step we don’t care about quadratic terms, and renamed $`2 \omega_{\mathbf{p}} \epsilon \to \epsilon`$. It is important when doing this that $`\omega_{\mathbf{p}} > 0`$: the positive sign of $`\epsilon`$ is sacred. Therefore, the poles are located at $`p^{0} = \pm \omega \quad i\epsilon`$. **Draw fgure.**

```math
\Pi ( x - y ) = - i \int đ^{3} \mathbf{p} e^{i \mathbf{p} \cdot ( \mathbf{x} \cdot \mathbf{y} )} đ p^{0} \frac{e^{- ip^{0} ( x^{0} - y^{0} )}}{( p^{0} + \omega_{\mathbf{p}} - i\epsilon ) ( - p^{0} + \omega_{\mathbf{p}} - i\epsilon )}
```

The $`dp^{0}`$ integrand $`f`$ has Res $`{}_{f} ( - \omega_{\mathbf{p}} + i\epsilon ) = \frac{1}{2 \pi} \frac{1}{2 \omega_{\mathbf{p}}} e^{i\omega_{\mathbf{p}} ( x^{0} - y^{0} )}`$, and Res $`{}_{f} ( \omega_{\mathbf{p}} - i\epsilon ) = \frac{1}{2 \pi} \frac{1}{2 \omega_{\mathbf{p}}} e^{- i\omega_{\mathbf{p}} ( x^{0} - y^{0} )}`$

Now we close the contour. We want exponential decay in $`e^{- ip^{0} ( x^{0} - y^{0} )}`$, so the half-plane we pick actually depends on $`\operatorname{sign} ( x^{0} - y^{0} )`$.

1. $`x^{0} >y^{0}`$. We close down, picking up the pole at $`\omega_{\mathbf{p}} - i\epsilon`$:

```math
I ( x^{0} - y^{0} ) = 2 \pi i \frac{1}{2 \pi} \frac{1}{2 \omega_{\mathbf{p}}} e^{- i\omega_{\mathbf{p}} ( x^{0} - y^{0} )} = \frac{i}{2 \omega_{\mathbf{p}}} e^{- i\omega_{\mathbf{p}} ( x^{0} - y^{0} )}
```

2. $`x^{0} <y^{0}`$. We close up, picking up the pole at $`- \omega_{\mathbf{p}} + i\epsilon`$. A similar calculation shows

```math
I ( x^{0} - y^{0} ) = \frac{i}{2 \omega_{\mathbf{p}}} e^{- i\omega_{\mathbf{p}} ( y^{0} - x^{0} )}
```

Finally, we can substitute this into $`\Pi ( x - y )`$ to get our result:

```math
\Pi ( x - y ) = \begin{cases} \int \frac{đ^{3} \mathbf{p}}{2 \omega_{\mathbf{p}}} e^{ip \cdot ( x - y )} |_{p^{0} = \omega_{\mathbf{p}}} , & x^{0} - y^{0} > 0 \\ \int \frac{đ^{3} \mathbf{p}}{2 \omega_{\mathbf{p}}} e^{ip \cdot ( y - x )} |_{p^{0} = \omega_{\mathbf{p}}} , & x^{0} - y^{0} < 0 \end{cases}
```

We will shortly see how this is equivalent to the time-ordered 2-point function, $`\langle 0 | T\phi ( x ) \phi ( y ) | 0 \rangle`$.

<div align="right"><a href="pdf/mit8_323_s23_rec03.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="02-1-2-applications--p2" href="pdf/mit8_323_s23_rec03.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

When learning QFT, it can be difcult to grasp the true value of Green’s functions. I’d like to make this very clear in the following statement, which we’ll spend some time trying to understand. Vacuum expectation values of products of free feld operators can be written in terms of Green’s functions of the wave equation (equation of motion). Today I’d like to give you some intuition playing around with these things, and relate them to the contour integrals we just talked about.

There are a lot of Green’s-adjacent functions we can write down, and here are some of them. Note that these expressions depend on 4-vectors $`x`$ and $`x^{\prime}`$, which can have diferent time components.

- Wightman functions $`G^{+} ( x, x^{\prime} ) = \langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle , \quad G^{-} ( x, x^{\prime} ) = \langle 0 | \phi ( x^{\prime} ) \phi ( x ) | 0 \rangle`$

- Schwinger/Hadamard functions $`iG ( x, x^{\prime} ) = \langle 0 | [ \phi ( x ) ,\phi ( x^{\prime} ) ] | 0 \rangle , \quad G^{( 1 )} ( x, x^{\prime} ) = \langle 0 |\{ \phi ( x ) ,\phi ( x^{\prime} ) \}| 0 \rangle`$

- Feynman $`( T - \ \text{ordered} )`$ function $`iG_{F} ( x, x^{\prime} ) = \langle 0 | T\phi ( x ) \phi ( x^{\prime} ) | 0 \rangle = \theta ( t - t^{\prime} ) G^{+} + \theta ( t^{\prime} - t ) G^{-}`$

- Retarded/advanced function $`G_{R} ( x, x^{\prime} ) = - \theta ( t - t^{\prime} ) G ( x, x^{\prime} ) , \quad G_{A} ( x, x^{\prime} ) = \theta ( t - t^{\prime} ) G ( x, x^{\prime} )`$

The fact that there are so many of basically the same thing, and that all of them have the names of some of the most important fgures in QFT, should tell you how important these are.

Using the Klein-Gordon equation $`( \partial^{2} + m^{2} ) \phi ( x ) = 0`$, we can see that $`G^{\pm}`$, and consequentially $`G , G^{( 1 )}`$ satisfy the homogenous equation

```math
( \partial_{x}^{2} + m^{2} ) \mathscr{G} ( x, x^{\prime} ) = 0
```

We can also evaluate the Klein-Gordon operator on the Feynman Green’s function:

```math
( \partial_{x}^{2} + m^{2} ) G_{F} ( x, x^{\prime} ) = ( \partial_{x}^{2} + m^{2} ) ( \theta ( t - t^{\prime} ) G^{+} ( x, x^{\prime} ) + \theta ( t^{\prime} - t ) G^{-} ( x, x^{\prime} ) )
```

It is very instructive to do this calculation. On each term, the derivative can act in 3 ways by the product rule. If both $`\partial_{x}`$ act on $`G^{+}`$ or $`G^{-}`$, the term added to the $`m^{2}`$ term vanishes by the equation of motion. The other terms can be evaluated by $`\partial_{t} \theta ( t - t^{\prime} ) = \delta ( t - t^{\prime} )`$ and the equal time commutation relations to fnd the Feynman Green’s function solves the inhomogenous Klein-Gordon equation with $`\delta`$-function source.

```math
( \partial_{x}^{2} + m^{2} ) G_{F} ( x, x^{\prime} ) = - \delta^{( 4 )} ( x - x^{\prime} )
```

```math
( \partial_{x}^{2} + m^{2} ) G_{R,A} ( x, x^{\prime} ) = \delta^{( 4 )} ( x - x^{\prime} ) \quad ( \text{ similar } \text{ computation } )
```

In this way the Feynman, retarded, and advanced functions are ‘true’ Green’s functions, while the Wightman, Schwinder, and Hadamard functions are not, being solutions of the homogenous equation of motion. In the general way we can build general solutions to the inhomogenous equations of motion out of these Green’s functions.

<a id="03-2-1-boundary-conditions"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p4" href="pdf/mit8_323_s23_rec03.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[PDF p. 4]</sup></a> <sup>Green’s Functions</sup>

## 2.1 Boundary Conditions

This begs the question: what is the diference between all of these Green’s functions? The answer lies in the boundary condition.

Observe that due to the presence of the $`\theta ( t - t^{\prime} )`$, the retarded function $`G_{R} ( x, x^{\prime} ) = - \theta ( t - t^{\prime} ) ( G^{+} - G^{-} )`$ vanishes unless $`t>t^{\prime}`$. Looking at the equation of motion, the Green’s function measures the response to a $`\delta`$-function which stimulates the feld at $`t = t^{\prime}`$. We could have instead chosen time to run backwards: the

```math
4
```

<div align="right"><a href="pdf/mit8_323_s23_rec03.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_rec03.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

Klein-Gordon equation is agnostic, since it is invariant under $`t \to - t`$. Doing so gives you the advanced Green’s function: instead of everything travelling forwards in time, the feld disturbances travel backwards.

The Feynman function is an average of the retarded and advanced solution. In QFT this is the right thing to do because the positive and negative frequency solutions to the equations of motion are on equal footing. That is, we have particles AND antiparticles, which can be mathematically treated as particles travelling backwards in time. Causality must be imposed on both. If I disturb my particle feld at time $`t`$, the response at time $`t^{\prime}`$ will be zero until $`t^{\prime} >t`$. For the antiparticle, the reverse is true.

To summarize: the Feynman, retarded, and advanced functions describe the propagation of feld disturbances subject to certain boundary conditions. In QFT, causality, along with the existence of antiparticles, make the Feynman Green’s function the right one to use.

<a id="04-2-2-integral-representations"></a>

## 2.2 Integral Representations

Integral representations for Green’s functions can be obtained by substituting the mode decomposition of $`\phi ( x )`$ and $`\phi ( x^{\prime} )`$ into the defnitions, and using properties of creation and annihilation operators. Let’s do this for the Feynman Green’s function, frst for $`t>t^{\prime}`$.

```math
G^{+} ( x, x^{\prime} ) |_{t>t^{\prime}} = \langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle = \int đ^{3} \mathbf{k} đ^{3} \mathbf{k}^{\prime} \frac{1}{( 2 \omega_{\mathbf{k}} 2 \omega_{\mathbf{k}^{\prime}} )^{1 / 2}} e^{- i\omega_{\mathbf{k}} t + i \mathbf{k} \cdot \mathbf{x}} e^{i\omega_{\mathbf{k} \prime} t^{\prime} i \mathbf{k}^{\prime} \cdot \mathbf{x}^{\prime}} \langle 0 | a_{\mathbf{k}} a_{\mathbf{k}^{\prime}}^{\dagger} | 0 \rangle
```

```math
= \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- ik \cdot ( x - x^{\prime} )} , \quad k^{0} = \omega_{\mathbf{k}}
```

```math
G^{+} ( x, x^{\prime} ) |_{t<t^{\prime}} = \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- ik \cdot ( x^{\prime} - x )} , \quad k^{0} = \omega_{\mathbf{k}}
```

But this should be familiar! In fact, this was the answer of something we computed earlier! We thus have

```math
G_{F} ( x, x^{\prime} ) = \Pi ( x - y ) = i \int đ^{4} p \frac{e^{ip \cdot ( x - y )}}{p^{2} + m^{2} - i\epsilon}
```

To the Feynman Greens function we have associated a very specifc integration contour, specifed by the $`i\epsilon`$ prescription. Note that because $`i\epsilon`$ is so small, we can either deform the contour away from the real line and keep the poles real, or deform the poles away from the real line and integrate over $`\mathbb{R}`$.

We can do the exact same thing for the advanced and retarded Greens functions, and compare them to

```math
4
```

the value of $`i \int đ p \frac{e^{ip \cdot ( x - y )}}{p^{2} + m^{2}}`$ with diferent choices of integration contour. To summarize: we can obtain each Greens function by performing some contour integral, with a specifc choice of integration contour specifying the boundary condition of our theory. They are given below. **Draw fgure.**

<div align="right"><a href="pdf/mit8_323_s23_rec03.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_rec03.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

![Figure 1 (p. 6)](images/mit8_323_s23_rec03-fig-p006-1.png)

_Figure 1 (p. 6)_

We may have done something quite peculiar to you today. We started with certain objects we like to study, these 2-point correlators, that are initially real-valued in position coordinates. But the choice of boundary conditions has imposed a specifc complex (or pole) structure in our theory, and so we add complex analysis to our QFT toolbox. By considering analytic continuations, these objects have a very profound analytic structure universal to all QFTs. This is an incredibly deep rabbit hole that has birthed entire felds, none of which we’ll have the time for.

I will mention one mindblowing (to me) application. We’ve discussed that in QFT, the Feynman Green’s function is the right one to use. By the residue theorem, no integrals change if we deform our contour, so long as we don’t cross any poles. We can therefore deform the contour from the real plane to the imaginary plane, and therefore compute integrals like the ones we’ve seen by integrating over purely imaginary time. If time is imaginary, then our metric becomes $`( - i^{2} , + , + , + ) = ( + , + , + , + )`$ which is now Euclidean. This is known as a Wick rotation. In this way, we can compute quantities in a Minkowski theory by converting to a theory in Euclidean space, which is essentially just a statistical feld theory at zero-temperature. That last part requires more explanation, which I’ll provide next week when you start talking about path-integrals. I emphasize this is only possible with the Feynman $`i\epsilon`$ prescription: if we used a retarded or advanced contour, then the poles obstruct us from deforming our contour to the imaginary axis.


---

[← Recitation 2](31-recitation-2.md) · [Contents](00-contents.md) · [Recitation 4 →](33-recitation-4.md)
