[← Recitation 1 Notes](26-recitation-1-notes.md) · [Contents](00-contents.md) · [Recitation 3 Notes →](28-recitation-3-notes.md)

---

# Recitation 2 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/MIT8_321F17_Rec2.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-recitation-2-sep-15-2017"></a>Recitation 2 (Sep. 15, 2017)

This discussion closely follows “A Modern Approach to Quantum Mechanics” by Townsend.

<a id="01-2-1-dirac-delta-distribution"></a>

## 2.1 Dirac Delta Distribution

The Dirac delta “function” is the object $`\delta ( x - x_{0} )`$ defined by the property that for all smooth (and compactly supported) functions $`f ( x )`$,

<a id="eq-2.1"></a>

```math
\int_{-\infty}^{\infty} d xf ( x ) \delta ( x - x_{0} ) = f ( x_{0} ) . \qquad \text{(2.1)}
```

This is not, in fact, a function, but rather a _distribution_, which is an object that can be integrated against test functions.

<!-- pdf2md:indent -->
Nevertheless, we as physicists will talk about it as though it is a function, and make statements about it outside the context of integration against a test function. The first such statement is

<a id="eq-2.2"></a>

```math
\delta ( x - x_{0} ) = 0 , \quad x \neq x_{0} , \qquad \text{(2.2)}
```

which we conclude by examining the defining property of the Dirac delta function. By setting $`f ( x ) = 1`$, we also have

<a id="eq-2.3"></a>

```math
\int_{-\infty}^{\infty} d x\delta ( x - x_{0} ) = 1 . \qquad \text{(2.3)}
```

<!-- pdf2md:indent -->
In order to discuss the Dirac delta function as though it were actually a proper function with these two properties, we can think of it as the limit of a sequence of functions with unit area and progressively sharper and sharper peaks around the point $`x_{0}`$. One such description of the Dirac delta function is

<a id="eq-2.4"></a>

```math
\delta ( x ) = \lim_{\lambda \to \infty} \frac{\sin ( \lambda x )}{\pi x} . \qquad \text{(2.4)}
```

The function $`\sin ( \lambda x ) / ( \pi x )`$ has unit area for all values of $`\lambda`$, and has a width of order $`1 /\lambda`$. Furthermore, it is well-behaved for all finite values of $`\lambda`$. Using

<a id="eq-2.5"></a>

```math
\frac{\sin ( \lambda x )}{\pi x} = \frac{1}{2 \pi} \int_{- \lambda}^{\lambda} d ke^{ikx} , \qquad \text{(2.5)}
```

we find another expression for the delta function,

<a id="eq-2.6"></a>

```math
\delta ( x ) = \frac{1}{2 \pi} \int_{-\infty}^{\infty} d k e^{ikx} . \qquad \text{(2.6)}
```

Thus, we see that we can define the Dirac delta function as the Fourier transform (or the inverse Fourier transform) of the identity operator.

<!-- pdf2md:indent -->
We can now derive several useful properties of the delta function. First, using change of variables, we see that for any nonzero $`a \in \mathbb{R}`$,

<a id="eq-2.7"></a>

<!-- pdf2md:fix \begin{aligned} \int_{-\infty}^{\infty} d xf ( x ) \delta ( ax ) &= \begin{cases} {}_{\tfrac{1}{a}} \int_{-\infty}^{\infty} \int d uf \left( \tfrac{u}{a} \right) \delta ( u ) , & a> 0 \\ {}_{\tfrac{1}{a}} \frac{-\infty}{\infty} d uf \left( \tfrac{u}{a} \right) \delta ( u ) , & a< 0 \end{cases} \\ &= \frac{1}{| a |} \int_{-\infty}^{\infty} d uf \left( \frac{u}{a} \right) \delta ( u ) \\ &= \frac{1}{| a |} f ( 0 ) . \end{aligned} \qquad \text{(2.7)} -->

```math
\begin{aligned} \int_{-\infty}^{\infty} d xf ( x ) \delta ( ax ) &= \begin{cases} \tfrac{1}{a} \int_{-\infty}^{\infty} d uf \left( \tfrac{u}{a} \right) \delta ( u ) , & a> 0 \\ \tfrac{1}{a} \int_{\infty}^{-\infty} d uf \left( \tfrac{u}{a} \right) \delta ( u ) , & a< 0 \end{cases} \\ &= \frac{1}{| a |} \int_{-\infty}^{\infty} d uf \left( \frac{u}{a} \right) \delta ( u ) \\ &= \frac{1}{| a |} f ( 0 ) . \end{aligned} \qquad \text{(2.7)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** In the two cases the factor 1/a had come out as an index, and the second integral sign with its limits (from ∞ to −∞) as a fraction.

<div align="right"><a href="pdf/MIT8_321F17_Rec2.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p9" href="pdf/MIT8_321F17_Rec2.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

Thus, we conclude that

<a id="eq-2.8"></a>

```math
\delta ( ax ) = \frac{1}{| a |} \delta ( x ) . \qquad \text{(2.8)}
```

<!-- pdf2md:indent -->
We can use this result to derive a more general identity. Suppose that $`g ( x )`$ is a function that has a single zero at $`x_{0} , g ( x_{0} ) = 0`$. We can then expand $`g ( x )`$ in a Taylor series about $`x = x_{0}`$ to yield

<a id="eq-2.9"></a>

```math
g ( x ) = g ( x_{0} ) + g^{\prime} ( x_{0} ) ( x - x_{0} ) + \cdots = g^{\prime} ( x_{0} ) ( x - x_{0} ) + \cdots , \qquad \text{(2.9)}
```

where $`g^{\prime} ( x ) = \tfrac{d g ( x )}{d x}`$. Using Eq. ([2.8](#eq-2.8)), we see then that

<a id="eq-2.10"></a>

```math
\delta ( g ( x ) ) = \frac{1}{| g^{\prime} ( x_{0} ) |} \delta ( x - x_{0} ) . \qquad \text{(2.10)}
```

Note that we can ignore the higher0order terms in the series expansion because the delta function vanishes except at $`x = x_{0}`$. More generally, if $`g ( x )`$ has zeroes at $`x = x_{1} ,\dots ,x_{n}`$, then

<a id="eq-2.11"></a>

```math
\delta ( g ( x ) ) = \sum_{i = 1}^{n} \frac{1}{| g^{\prime} ( x_{i} ) |} \delta ( x - x_{i} ) . \qquad \text{(2.11)}
```

A particular example of Eq. ([2.11](#eq-2.11)) that comes up frequently in physics is

<a id="eq-2.12"></a>

```math
\delta \left( x^{2} - a^{2} \right) = \frac{1}{2 | a |} [ \delta ( x - a ) + \delta ( x + a ) ] . \qquad \text{(2.12)}
```

<!-- pdf2md:indent -->
Finally, we can consider the integral and derivative of the delta function. The integral of the delta function satisfies

<a id="eq-2.13"></a>

<!-- pdf2md:fix \int_{-\infty}^{x} d y\delta ( y - a ) = \begin{cases} 0 , & x<a \\ 1 , & x > a \end{cases} : = \theta ( x - a ) , \qquad \text{(2.13)} -->

```math
\int_{-\infty}^{x} d y\delta ( y - a ) = \begin{cases} 0 , & x<a \\ 1 , & x > a \end{cases} : = \theta ( x - a ) , \qquad \text{(2.13)}
```

where $`\theta ( x - a )`$ is the unit step function, called the _Heaviside step function_. The derivative of the Dirac delta function can only be defined in the context of integration against a compactly supported, smooth function. In this case, we evaluate the integral against $`\delta^{\prime} ( x )`$ using integration by parts:

<a id="eq-2.14"></a>

```math
\int_{-\infty}^{\infty} d xf ( x ) \delta^{\prime} ( x ) = f ( x ) \delta ( x ) |_{-\infty}^{\infty} - \int_{-\infty}^{\infty} d xf^{\prime} ( x ) \delta ( x ) = - f^{\prime} ( 0 ) , \qquad \text{(2.14)}
```

where in the last step we have used the fact that $`f ( x )`$ must vanish at $`\pm \infty`$ because it is compactly supported. This defines the action of integration against $`\delta^{\prime} ( x )`$.

<a id="02-2-2-gaussian-integrals"></a>

## 2.2 Gaussian Integrals

As we continue to discuss systems with continuous spectra, we will often find ourselves needing to evaluate Gaussian integrals. We will now discuss the standard tricks used to evaluate such integrals.

<!-- pdf2md:indent -->
First, we consider the integral

<a id="eq-2.15"></a>

```math
I ( a ) = \int_{-\infty}^{\infty} d xe^{- ax^{2}} , \qquad \text{(2.15)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec2.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p10" href="pdf/MIT8_321F17_Rec2.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 10]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

with $`\operatorname{Re} a> 0`$. We can evaluate this integral by squaring it and converting to polar coordinates:

<a id="eq-2.16"></a>

```math
\begin{aligned} I^{2} ( a ) &= \int_{-\infty}^{\infty} d xe^{- ax^{2}} \int_{-\infty}^{\infty} d ye^{- ay^{2}} \\ &= \int_{-\infty}^{\infty} d x d ye^{- a ( x^{2} + y^{2} )} \\ &= \int_{0}^{2 \pi} d \theta \int_{0}^{\infty} r d re^{- ar^{2}} \\ &= \frac{\pi}{a} . \end{aligned} \qquad \text{(2.16)}
```

Thus,

<a id="eq-2.17"></a>

```math
I ( a ) = \sqrt{\frac{\pi}{a}} . \qquad \text{(2.17)}
```

<!-- pdf2md:indent -->
Next, we consider the more general integral

<a id="eq-2.18"></a>

```math
I ( a,b ) = \int_{-\infty}^{\infty} d xe^{- ax^{2} + bx} . \qquad \text{(2.18)}
```

Completing the square in the exponent, we can write this as

<a id="eq-2.19"></a>

```math
I(a,b) = \int_{-\infty}^{\infty} dx \ e^{-a(x-\frac{b}{2a})^2 + \frac{b^2}{4a}}. \qquad \text{(2.19)}
```

We can then shift the integral by $`x \to x + \tfrac{b}{2 a}`$, yielding

<a id="eq-2.20"></a>

```math
I(a,b) = e^{\frac{b^2}{4a}} \int_{-\infty}^{\infty} dx \ e^{-ax^2} = e^{\frac{b^2}{4a}} \sqrt{\frac{\pi}{a}}. \qquad \text{(2.20)}
```

<!-- pdf2md:indent -->
We can also evaluate integrals of the form

<a id="eq-2.21"></a>

```math
\int_{-\infty}^{\infty} d xx^{2} e^{- ax^{2}} = - \frac{d}{d a} \int_{-\infty}^{\infty} d xe^{- ax^{2}} = - \frac{d}{d a} I ( a ) = \frac{1}{2} \sqrt{\frac{\pi}{a^{3}}} \qquad \text{(2.21)}
```

and

<a id="eq-2.22"></a>

```math
\int_{-\infty}^{\infty} d xx^{4} e^{- ax^{2}} = \frac{d^{2}}{d a^{2}} \int_{-\infty}^{\infty} d xe^{- ax^{2}} = \frac{d^{2}}{d a^{2}} I ( a ) = \frac{3}{4} \sqrt{\frac{\pi}{a^{5}}} . \qquad \text{(2.22)}
```

This approach can be extended in the obvious way to evaluate integrals with higher even powers of $`x`$ in the integrand. Note that integrals with odd powers of $`x`$ in the integrand vanish by symmetry.

<!-- pdf2md:indent -->
Finally, we can use contour integration to generalize the result in Eq. ([2.17](#eq-2.17)) to the case $`\operatorname{Re} a \geq 0`$. Consider the closed contour integral

<a id="eq-2.23"></a>

```math
\oint d ze^{- az^{2}} \qquad \text{(2.23)}
```

for positive $`a \in \mathbb{R}`$ over the contour shown in Fig. 1. The integrand is analytic within the contour, and so the residue theorem tells us that

<a id="eq-2.24"></a>

```math
\oint d ze^{- az^{2}} = 0 . \qquad \text{(2.24)}
```

At any point on the contour, we can parametrize $`z`$ as

<a id="eq-2.25"></a>

```math
z = re^{i\theta} = r ( \cos \theta + i \sin \theta ) . \qquad \text{(2.25)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec2.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 10]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p11" href="pdf/MIT8_321F17_Rec2.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 11]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

![Figure 1 (p. 11)](images/MIT8_321F17_Rec2-fig-p004-1.png)

_Figure 1 (p. 11)_

<div align="center">

Figure 1: A closed contour in the complex $`z`$ plane.

</div>

On the two circular arcs of the contour, the integrand is then

<a id="eq-2.26"></a>

```math
e^{- aR^{2} e^{i 2 \theta}} = e^{- aR^{2} [ \cos ( 2 \theta ) + i \sin ( 2 \theta ) ]} . \qquad \text{(2.26)}
```

As $`R \to \infty`$, this integrand goes exponentially to zero for $`0 <\theta <\pi / 4`$ and $`\pi <\theta < 5 \pi / 4`$, which are the ranges of $`\theta`$ on the circular arcs of the contour. Thus, in this limit the circular arcs do not contribute to the integral.

<!-- pdf2md:indent -->
In the $`R \to \infty`$ limit, we parametrize the diagonal line by $`z = re^{i\pi / 4}`$ with $`r`$ running from +$`\infty`$ to $`-\infty`$, and the horizontal line by $`z = x`$ with $`x`$ running from $`-\infty`$ to +$`\infty`$. Making these changes of variables, we then have

<a id="eq-2.27"></a>

```math
\oint d ze^{- az^{2}} = \int_{-\infty}^{\infty} d xe^{- ax^{2}} + e^{i\pi / 4} \int_{\infty}^{-\infty} d re^{- iar^{2}} = 0 , \qquad \text{(2.27)}
```

where we have used $`e^{i\pi / 2} = i`$. Thus,

<a id="eq-2.28"></a>

```math
\int_{-\infty}^{\infty} d re^{- iar^{2}} = e^{- i\pi / 4} \int_{-\infty}^{\infty} d xe^{- ax^{2}} = e^{- i\pi / 4} \sqrt{\frac{\pi}{a}} = \sqrt{\frac{\pi}{ia}} , \qquad \text{(2.28)}
```

so long as we take the branch where $`\sqrt{i} = e^{i\pi / 4}`$. This matches Eq. ([2.17](#eq-2.17)) with $`a \to ia`$, so we conclude that Eq. ([2.17](#eq-2.17)) holds for $`\operatorname{Re} a \geq 0`$.


---

[← Recitation 1 Notes](26-recitation-1-notes.md) · [Contents](00-contents.md) · [Recitation 3 Notes →](28-recitation-3-notes.md)
