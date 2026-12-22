[← Lecture 10 Notes](11-lecture-10-notes.md) · [Contents](00-contents.md) · [Lecture 12 Notes →](13-lecture-12-notes.md)

---

# Lecture 11 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p52" href="pdf/MIT8_321F17_lec11.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 52]</sup></a> <sup>Lecture 11 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-11-oct-16-2017"></a>Lecture 11 (Oct. 16, 2017)

## <a id="s-11-1-path-integrals"></a>11.1 Path Integrals

As we have seen, the amplitude for a state to “propagate” from coordinates $`( x,t )`$ to $`( x^{\prime} ,t^{\prime} )`$ is given by the propagator,

<a id="eq-11.1"></a>

```math
K \left( x^{\prime} ,t^{\prime} ; x,t \right) = \int [ \mathcal{D} x ] e^{iS [ x ( t ) ] / \hbar} , \qquad \text{(11.1)}
```

where $`S [ x ( t ) ]`$ is the classical action of the path $`x ( t )`$,

<a id="eq-11.2"></a>

```math
S [ x ( t ) ] = \int d t^{\prime} L \left( x, \dot{x} , t^{\prime} \right) , \qquad \text{(11.2)}
```

for $`L`$ the classical Lagrangian. The integration in the path integral is over all possible paths $`x ( t )`$.

We need to define this precisely. In particular, we need to write a measure on the space of paths in order to know how to properly integrate over all paths. The strategy will be to start with the definition of $`K`$, and then derive the path integral and the appropriate definition of the measure. Then we will go back and recompute $`K`$ for a free particle.

The starting point of deriving the path integral is to use the composition law for $`K`$, which comes from the composition law for the time-evolution operator. Recall that the propagator $`K`$ is the matrix element

<a id="eq-11.3"></a>

```math
K \left( x, t ; x^{\prime} ,t^{\prime} \right) = \langle x | U \left( t^{\prime} ,t \right) | x \rangle . \qquad \text{(11.3)}
```

From the composition law, we have

<a id="eq-11.4"></a>

```math
\begin{aligned} K ( x_{N} ,t_{N} ; x_{0} ,t_{0} ) &= \int \prod_{k = 1}^{N - 1} d x_{k} K ( x_{N} ,t_{N} ; x_{N - 1} ,t_{N - 1} ) \cdots K ( x_{1} ,t_{1} ; x_{0} ,t_{0} ) \\ &= \int \prod_{k = 1}^{N - 1} d x_{k} \langle x_{N} | U ( t_{N} ,t_{N - 1} ) | x_{N - 1} \rangle \cdots \langle x_{1} | U ( t_{1} ,t_{0} ) | x_{0} \rangle \\ &= \int \prod_{k = 1}^{N - 1} d x_{k} \langle x_{N} | e^{- i\epsilon H/ \hbar} | x_{N - 1} \rangle \cdots \langle x_{1} | e^{- i\epsilon H/ \hbar} | x_{0} \rangle , \end{aligned} \qquad \text{(11.4)}
```

where $`\epsilon = t/N`$. This expression holds in general for time-dependent Hamiltonians, if we understand each occurrence of $`H`$ in the expression above to be a function of the time.

We now consider a single matrix element in this expression,

<a id="eq-11.5"></a>

```math
\langle x_{j + 1} | e^{- i\epsilon H/ \hbar} | x_{j} \rangle = \langle x_{j + 1} | e^{- i\epsilon ( T + V ) / \hbar} | x_{j} \rangle , \qquad \text{(11.5)}
```

where

<a id="eq-11.6"></a>

```math
T = \frac{p^{2}}{2 m} , \quad V = V ( x ) . \qquad \text{(11.6)}
```

Note that

<a id="eq-11.7"></a>

<!-- pdf2md:fix e^{- i\epsilon ( T + V ) / \hbar} = 1 - \frac{i\epsilon ( T + V )}{\hbar} - \frac{\epsilon^{2} ( T + V )^{2}}{2 \hbar^{2}} + \cdots = e^{- i\epsilon T / \hbar} e^{- i\epsilon V/ \hbar} + O \left( \epsilon^{2} \right) . \qquad \text{(11.7)} -->

```math
e^{- i\epsilon ( T + V ) / \hbar} = 1 - \frac{i\epsilon ( T + V )}{\hbar} - \frac{\epsilon^{2} ( T + V )^{2}}{2 \hbar^{2}} + \cdots = e^{- i\epsilon T / \hbar} e^{- i\epsilon V/ \hbar} + \mathcal{O} \left( \epsilon^{2} \right) . \qquad \text{(11.7)}
```
<!-- mdBun:improved by="Claude" -->

Thus, if we take $`\epsilon \to 0 ,N \to \infty`$ with $`N\epsilon`$ fixed, then we can use

<a id="eq-11.8"></a>

```math
e^{- i\epsilon ( T + V ) / \hbar} \xrightarrow{\epsilon \to 0} e^{- i\epsilon T/ \hbar} e^{- i\epsilon V/ \hbar} . \qquad \text{(11.8)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec11.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 52]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p53" href="pdf/MIT8_321F17_lec11.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 53]</sup></a> <sup>Lecture 11 8.321 Quantum Theory I, Fall 2017</sup>

We can only make this replacement legally in this limit, as these two expressions differ at higher orders.

We now choose $`\epsilon`$ small so that we can safely omit the <span class="fix" data-was="&#36;&#96;O \left( \epsilon^{2} \right)&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} \left( \epsilon^{2} \right)`$</span> terms above. We then have

<a id="eq-11.9"></a>

```math
\begin{aligned} & \quad \langle x_{j + 1} | e^{- i\epsilon H/ \hbar} | x_{j} \rangle \xrightarrow{\epsilon \to 0} \langle x_{j + 1} | e^{- i\epsilon p^{2} / 2 m \hbar} e^{- i\epsilon V/ \hbar} | x_{j} \rangle \\ &= \langle x_{j + 1} | e^{- i\epsilon p^{2} / 2 m \hbar} | x_{j} \rangle e^{- i\epsilon V ( x_{j} ) / \hbar} . \end{aligned} \qquad \text{(11.9)}
```

We see then that we only have to evaluate the matrix element for a free particle. We can evaluate this by inserting the resolution of the identity in the momentum basis, which results in taking a Fourier transform:

<a id="eq-11.10"></a>

```math
\begin{aligned}
\langle x_{j+1}|e^{-i\epsilon p^2/2m\hbar}|x_j\rangle &= \int dp_j \langle x_{j+1}|p_j\rangle\langle p_j|e^{-i\epsilon p^2/2m\hbar}|x_j\rangle \\ 
&= \int \frac{dp_j}{2\pi\hbar} e^{ip_j(x_{j+1}-x_j)/\hbar} e^{-i\epsilon p_j^2/2m\hbar} \\ 
&= \sqrt{\frac{m}{2\pi i\hbar\epsilon}} e^{\frac{im(x_{j+1}-x_j)^2}{2\hbar\epsilon}}.
\end{aligned} \qquad \text{(11.10)}
```

This is the same result we found in the last lecture.

Thus, we have

<a id="eq-11.11"></a>

```math
\langle x_{j+1}|e^{-i\epsilon H/\hbar}|x_j\rangle \xrightarrow{\epsilon \to 0} \sqrt{\frac{m}{2\pi i\hbar\epsilon}}e^{i\left[\frac{m(x_{j+1}-x_j)^2}{2\hbar\epsilon}-\frac{\epsilon V(x_j)}{\hbar}\right]}. \qquad \text{(11.11)}
```

We then have

<a id="eq-11.12"></a>

```math
K(x_N, t_N; x_0, t_0) = \lim_{\substack{\epsilon \to 0 \\ N \to \infty \\ N\epsilon = t_N - t_0}} \left(\frac{m}{2\pi i\hbar \epsilon}\right)^{N/2} \int \prod_{k=1}^{N-1} \mathrm{d}x_k \ e^{i\sum_{j=0}^{N-1} \left[\frac{m(x_{j+1} - x_j)^2}{2\hbar \epsilon} - \frac{\epsilon V(x_j)}{\hbar}\right]}. \qquad \text{(11.12)}
```

In the limit $`\epsilon \to 0`$, we have

<a id="eq-11.13"></a>

```math
x_{j + 1} - x_{j} \approx \epsilon \frac{d x}{d t} , \qquad \text{(11.13)}
```

which gives us

<a id="eq-11.14"></a>

```math
\frac{( x_{j + 1} - x_{j} )^{2}}{\epsilon} \approx \epsilon \left( \frac{d x}{d t} \right)^{2} . \qquad \text{(11.14)}
```

Thus,

<a id="eq-11.15"></a>

```math
\begin{aligned} & \quad \sum_{j = 0}^{N - 1} \left[ \frac{m ( x_{j + 1} - x_{j} )^{2}}{2 \hbar \epsilon} - \frac{\epsilon V ( x_{j} )}{\hbar} \right] \xrightarrow{\epsilon \to 0} \frac{1}{\hbar} \int d t \left[ \frac{1}{2} m \left( \frac{d x}{d t} \right)^{2} - V ( x ) \right] \\ &= \frac{1}{\hbar} \int_{t_{0}}^{t_{N}} d tL ( x, \dot{x} , t ) , \end{aligned} \qquad \text{(11.15)}
```

where $`L`$ is the classical Lagrangian. This is the desired result. We now define the path integral formally through the limiting process

<a id="eq-11.16"></a>

```math
\int [\mathcal{D}x] e^{iS[x(t)]/\hbar} := \lim_{\substack{\epsilon \to 0 \\ N \to \infty \\ N\epsilon = t_N - t_0}} \left(\frac{m}{2\pi i\hbar \epsilon}\right)^{N/2} \int \prod_{k=1}^{N-1} \mathrm{d}x_k \ e^{i\sum_{j=0}^{N-1} \left[\frac{m(x_{j+1} - x_j)^2}{2\hbar \epsilon} - \frac{\epsilon V(x_j)}{\hbar}\right]}. \qquad \text{(11.16)}
```

The factor in front of the product of integrals is required to make sure that the limit exists.

<div align="right"><a href="pdf/MIT8_321F17_lec11.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 53]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p54" href="pdf/MIT8_321F17_lec11.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 54]</sup></a> <sup>Lecture 11 8.321 Quantum Theory I, Fall 2017</sup>

Now we will recalculate the free particle propagator. Let us choose the number of steps to be a power of two, $`N = 2^{n}`$, and let us define

<a id="eq-11.17"></a>

```math
K_{N} = \left( \frac{mN}{2 \pi i \hbar t} \right)^{N/ 2} \int \prod_{k = 0}^{N - 1} d x_{k} e^{\tfrac{imN}{2 \hbar t} \sum_{j} ( x_{j + 1} - x_{j} )^{2}} . \qquad \text{(11.17)}
```

Again, we have $`\epsilon = t/N`$. Expanding all of the squares, we see that

<a id="eq-11.18"></a>

```math
\sum_{j} ( x_{j + 1} - x_{j} )^{2} = x_{0}^{2} + 2 x_{1}^{2} + 2 x_{2}^{2} + \cdots + 2 x_{N - 1}^{2} + x_{N}^{2} - 2 x_{0} x_{1} - 2 x_{1} x_{2} -\cdots - 2 x_{N - 1} x_{N} . \qquad \text{(11.18)}
```

We now carry out all of the odd integrals first, which will cause the problem to simplify. We find

<a id="eq-11.19"></a>

<!-- pdf2md:fix \begin{aligned} K_{N} &= \int \prod_{j \text{ even }} d x_{j} \int \prod_{k \text{ odd }} d x_{k} \left( \frac{m 2^{n}}{2 \pi i \hbar t} \right) e^{\tfrac{im 2 n}{2 \hbar t} [ 2 x_{k}^{2} + x_{k - 1}^{2} + x_{k + 1}^{2} - 2 x_{k} ( x_{k - 1} + x_{k + 1} ) ]} \\ &= \int \prod_{j \text{ even }} d x_{j} \int \prod_{k \text{ odd }} d x_{k} \left( \frac{m 2^{n}}{2 \pi i \hbar t} \right) e^{\tfrac{im 2 n}{2 \hbar t}} \left[ {}^{2} \left( x_{k} - \tfrac{{}^{x} k - 1 + {}^{x} k + 1}{2} \right)^{{}^{2} +}{}_{\tfrac{1}{2}} \frac{( x^{2}}{k + 1} \frac{+ x^{2}}{k - 1}_{k + 1 k - 1}^{) - x x} \right] \\ &= \left( \frac{m 2^{n - 1}}{2 \pi i \hbar t} \right)^{2^{n - 2}} \int \prod_{\ell = 0}^{2^{n - 1} - 1} d x_{2 \ell} e^{{}^{\tfrac{im 2 n - 1}{2 \hbar t}} \sum_{\ell = 0}^{2 n -&#45; 1 1} ( x_{2 \ell + 2} - x_{2 \ell} )^{2}} \\ &= K_{N/ 2} . \end{aligned} \qquad \text{(11.19)} -->

```math
\begin{aligned} K_{N} &= \int \prod_{j \text{ even }} d x_{j} \int \prod_{k \text{ odd }} d x_{k} \left( \frac{m 2^{n}}{2 \pi i \hbar t} \right) e^{\tfrac{im 2^{n}}{2 \hbar t} [ 2 x_{k}^{2} + x_{k - 1}^{2} + x_{k + 1}^{2} - 2 x_{k} ( x_{k - 1} + x_{k + 1} ) ]} \\ &= \int \prod_{j \text{ even }} d x_{j} \int \prod_{k \text{ odd }} d x_{k} \left( \frac{m 2^{n}}{2 \pi i \hbar t} \right) e^{\tfrac{im 2^{n}}{2 \hbar t} \left[ 2 \left( x_{k} - \tfrac{x_{k - 1} + x_{k + 1}}{2} \right)^{2} + \tfrac{1}{2} \left( x_{k + 1}^{2} + x_{k - 1}^{2} \right) - x_{k + 1} x_{k - 1} \right]} \\ &= \left( \frac{m 2^{n - 1}}{2 \pi i \hbar t} \right)^{2^{n - 2}} \int \prod_{\ell = 0}^{2^{n - 1} - 1} d x_{2 \ell} e^{\tfrac{im 2^{n - 1}}{2 \hbar t} \sum_{\ell = 0}^{2^{n - 1} - 1} ( x_{2 \ell + 2} - x_{2 \ell} )^{2}} \\ &= K_{N/ 2} . \end{aligned} \qquad \text{(11.19)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The exponents of the three rows, set in very small type, had come apart (2ⁿ as “2 n”, the bracket of the second row outside its exponent, the sum of the third scattered); they are written out from the page.

We see then that

<a id="eq-11.20"></a>

```math
K_{2^{n}} = K_{2^{n - 1}} = K_{2^{n - 2}} = \cdots = K_{1} = \sqrt{\frac{m}{2 \pi i \hbar t}} e^{\tfrac{im}{2 \hbar t} ( x_{N} - x_{0} )^{2}} . \qquad \text{(11.20)}
```

Thus, we have recovered the expected result.

We can explicitly evaluate the path integral for any system in which the potential is at most quadratic in $`x,x`$˙ . We will see several examples on the homework.

The path integral formulation seems unwieldy. Why does anyone bother with this? This is a completely different way of formulating quantum mechanics than we have seen previously, but it is completely equivalent to our other formulations, so what is the use? Feynman emphasized that different formulations, even though they are mathematically equivalent, may each be useful for describing different systems. Furthermore, we can use a given formulation to generalize quantum mechanics, and the different formalisms may not be equivalent in these generalizations. Finally, as Feynman says, it feels psychologically different to be thinking about the same physics from a completely different perspective. In practice, path integrals are not usually a practical way of solving problems. However, the path integral gives us quantum intuition, which allows us to say many things about how systems will behave, even if we cannot solve them exactly.

**11.1.1 Technical Details**

For each time step, we wrote

<a id="eq-11.21"></a>

```math
\langle x_{j+1}|e^{-i\epsilon H/\hbar}|x_j\rangle = e^{-\frac{i\epsilon m}{2\hbar}\left(\frac{x_{j+1}-x_j}{2}\right)-\frac{i\epsilon}{\hbar}V(x_j)}. \qquad \text{(11.21)}
```

It seems arbitrary that we wrote

<a id="eq-11.22"></a>

```math
e^{- i\epsilon ( T + V ) / \hbar} \approx e^{- i\epsilon T/ \hbar} e^{- i\epsilon V/ \hbar} \qquad \text{(11.22)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec11.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 54]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p55" href="pdf/MIT8_321F17_lec11.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 55]</sup></a> <sup>Lecture 11 8.321 Quantum Theory I, Fall 2017</sup>

instead of

<a id="eq-11.23"></a>

```math
e^{- i\epsilon ( T + V ) / \hbar} \approx e^{- i\epsilon V/ \hbar} e^{- i\epsilon T/ \hbar} , \qquad \text{(11.23)}
```

in which case we would have had $`V ( x_{j + 1} )`$ in the exponent of Eq. ([11.21](#eq-11.21)) instead of $`V ( x_{j} )`$. Either is a perfecetly good choice to the order at which we are working. A more symmetric choice is to use $`V \left( \tfrac{x_{j} + x_{j + 1}}{2} \right)`$.

This choice is very important for the particle in a magnetic field described by a vector potential $`\boldsymbol{A}`$ (through $`\boldsymbol{B} = \nabla \times \boldsymbol{A}`$). In this system, the Lagrangian is

<a id="eq-11.24"></a>

```math
L = \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + e \boldsymbol{A} \cdot \frac{d \boldsymbol{x}}{d t} - V ( \boldsymbol{x} ) . \qquad \text{(11.24)}
```

Here, in the quantum mechanical path integral we must use

<a id="eq-11.25"></a>

```math
\boldsymbol{A} \to \boldsymbol{A} \left( \frac{x_{j} + x_{j + 1}}{2} \right) . \qquad \text{(11.25)}
```

See the homework for more on this.


---

[← Lecture 10 Notes](11-lecture-10-notes.md) · [Contents](00-contents.md) · [Lecture 12 Notes →](13-lecture-12-notes.md)
