[← Lecture 9 Notes](10-lecture-9-notes.md) · [Contents](00-contents.md) · [Lecture 11 Notes →](12-lecture-11-notes.md)

---

# Lecture 10 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p49" href="pdf/MIT8_321F17_lec10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 49]</sup></a> <sup>Lecture 10 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-10-oct-11-2017"></a>Lecture 10 (Oct. 11, 2017)

## <a id="s-10-1-path-integral-formulation-of-quantum-mechanics"></a>10.1 Path Integral Formulation of Quantum Mechanics

**10.1.1 The Propagator**

In the last lecture, we introduced the propagator,

<a id="eq-10.1"></a>

```math
K(\boldsymbol{x},t;\boldsymbol{x}',t_0) = \sum_{a'} \langle \boldsymbol{x} | a' \rangle e^{-iE_{a'}(t-t_0)/\hbar} \langle a' | \boldsymbol{x}' \rangle = \langle \boldsymbol{x} | U(t,t_0) | \boldsymbol{x}' \rangle. \qquad \text{(10.1)}
```

In terms of the propagator, we can write the wavefunction in the form

<a id="eq-10.2"></a>

```math
\psi ( \boldsymbol{x} ,t ) = \int_{-\infty}^{\infty} d^{d} x^{\prime} K \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} \right) \psi \left( \boldsymbol{x}^{\prime} ,t_{0} \right) , \qquad \text{(10.2)}
```

From the Schrödinger equation, assuming a Hamiltonian of the form

<a id="eq-10.3"></a>

```math
H = \frac{\boldsymbol{p}^{2}}{2 m} + V ( \boldsymbol{x} ) , \qquad \text{(10.3)}
```

the propagator must satisfy the differential equation

<a id="eq-10.4"></a>

```math
\left(i\hbar\partial_t + \frac{\hbar^2}{2m}\nabla^2 - V(\boldsymbol{x})\right)K\big(\boldsymbol{x},t;\boldsymbol{x}',t_0\big) = 0\,. \qquad \text{(10.4)}
```

Furthermore, it must satisfy

<a id="eq-10.5"></a>

```math
\lim_{t \to t_{0}} K \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} \right) = \delta^{( d )} \left( \boldsymbol{x} - \boldsymbol{x}^{\prime} \right) . \qquad \text{(10.5)}
```

A convenient related quantity is the _retarded propagator_

<a id="eq-10.6"></a>

```math
K_{\text{ ret }} \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} \right) = \theta ( t - t_{0} ) K ( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} ) . \qquad \text{(10.6)}
```

The retarded propagator satisfies

<a id="eq-10.7"></a>

```math
\left( i \hbar \partial_{t} + \frac{\hbar^{2}}{2 m} \nabla^{2} - V ( \boldsymbol{x} ) \right) K_{\text{ ret }} \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t^{\prime} \right) = i \hbar \delta^{( d )} ( \boldsymbol{x} - \boldsymbol{x}^{\prime} ) \delta ( t - t^{\prime} ) , \qquad \text{(10.7)}
```

i.e., it is a Green’s function for the Schrödinger equation (a solution of the Schrödinger equation with a delta function source or forcing term).

Alternatively, we can think of the propagator as

<a id="eq-10.8"></a>

```math
K \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} \right) = \langle \boldsymbol{x} ,t | \boldsymbol{x}^{\prime} ,t_{0} \rangle , \qquad \text{(10.8)}
```

which follows from its definition.

As an example, consider the free particle in one dimension, with Hamiltonian

<a id="eq-10.9"></a>

```math
H = \frac{p^{2}}{2 m} . \qquad \text{(10.9)}
```

The propagator in this case is given by

<a id="eq-10.10"></a>

<!-- pdf2md:fix \begin{aligned} K \left( x, t ; x^{\prime} , t^{\prime} \right) &= \int d p \langle x | p \rangle e^{- \tfrac{i}{\hbar} \tfrac{p 2}{2 m} ( t - t^{\prime} )} \langle p | x^{\prime} \rangle \\ &= \int \frac{d p}{2 \pi \hbar} e^{ip ( x - x^{\prime} ) - \tfrac{i}{\hbar} \tfrac{p 2}{2 m} ( t - t^{\prime} )} \\ &= \sqrt{\frac{m}{2 \pi i \hbar ( t - t^{\prime} )}} e^{i \tfrac{m ( x - x^{\prime} ) 2}{2 \hbar ( t - t \prime )}} . \end{aligned} \qquad \text{(10.10)} -->

```math
\begin{aligned} K \left( x, t ; x^{\prime} , t^{\prime} \right) &= \int d p \langle x | p \rangle e^{- \tfrac{i}{\hbar} \tfrac{p^{2}}{2 m} ( t - t^{\prime} )} \langle p | x^{\prime} \rangle \\ &= \int \frac{d p}{2 \pi \hbar} e^{ip ( x - x^{\prime} ) - \tfrac{i}{\hbar} \tfrac{p^{2}}{2 m} ( t - t^{\prime} )} \\ &= \sqrt{\frac{m}{2 \pi i \hbar ( t - t^{\prime} )}} e^{i \tfrac{m ( x - x^{\prime} )^{2}}{2 \hbar ( t - t^{\prime} )}} . \end{aligned} \qquad \text{(10.10)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** In the exponents p² and (x − x′)² had lost their squares, and two primes stood on the line.

<div align="right"><a href="pdf/MIT8_321F17_lec10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 49]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p50" href="pdf/MIT8_321F17_lec10.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 50]</sup></a> <sup>Lecture 10 8.321 Quantum Theory I, Fall 2017</sup>

The propagator has a number of properties that make it useful to calculate. The first is related to quantum statistical mechanics. We define the partition function as

<a id="eq-10.11"></a>

```math
G ( t ) = \int d^{d} xK ( \boldsymbol{x} ,t ; \boldsymbol{x} , 0 ) = \sum_{a^{\prime}} e^{- iE_{a \prime} t/ \hbar} . \qquad \text{(10.11)}
```

If we analytically continue to imaginary time, $`t = - i \hbar \beta`$, then this yields the familiar partition function of statistical mechanics:

<a id="eq-10.12"></a>

```math
G ( - i \hbar \beta ) = \sum_{a^{\prime}} e^{- \beta E_{a \prime}} : = Z. \qquad \text{(10.12)}
```

Another useful quantity is the Fourier transform of the partition function,

<a id="eq-10.13"></a>

```math
\tilde{G} ( E ) = - i \int d tG_{\text{ ret }} ( t ) e^{iEt/ \hbar} = - i \sum_{a^{\prime}} \int_{0}^{\infty} d te^{i ( E - E_{a \prime} ) t/ \hbar} , \qquad \text{(10.13)}
```

where $`G_{\text{ ret }} ( t ) = \theta ( t ) G ( t )`$. In order to make this integral converge, we take $`E \to E + i\epsilon`$, which then yields

<a id="eq-10.14"></a>

```math
\tilde{G} ( E ) = \sum_{a^{\prime}} \frac{\hbar}{E - E_{a^{\prime}} + i\epsilon} . \qquad \text{(10.14)}
```

The poles of $`\tilde{G}`$ in the limit $`\epsilon \to 0`$ describe the energy spectrum of the system.

We can also use the Fourier transform of the partition function to find the density of states. The density of states is defined as

<a id="eq-10.15"></a>

```math
\rho ( E ) = \sum_{a^{\prime}} \delta ( E - E_{a^{\prime}} ) . \qquad \text{(10.15)}
```

Using the property

<a id="eq-10.16"></a>

```math
\begin{aligned} \lim_{\epsilon \to 0} \operatorname{Im} \frac{1}{E - E^{\prime} + i\epsilon} &= \lim_{\epsilon \to 0} \frac{- \epsilon}{( E - E^{\prime} )^{2} + \epsilon^{2}} \\ &= - \pi \delta \left( E - E^{\prime} \right) , \end{aligned} \qquad \text{(10.16)}
```

we see that we can write the density of states as

<a id="eq-10.17"></a>

```math
\rho ( E ) = - \frac{1}{\pi \hbar} \operatorname{Im} \tilde{G} ( E ) . \qquad \text{(10.17)}
```

**10.1.2 Path Integrals**

From the composition property of time evolution,

<a id="eq-10.18"></a>

```math
U ( t,t_{0} ) = U \left( t, t^{\prime} \right) U \left( t^{\prime} ,t_{0} \right) , \quad t>t^{\prime} >t_{0} , \qquad \text{(10.18)}
```

we see that the propagator satisfies a similar composition property,

<a id="eq-10.19"></a>

```math
K \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} \right) = \int d^{d} \tilde{x} K \left( \boldsymbol{x} ,t ; \tilde{\boldsymbol{x}} , \tilde{t} \right) K \left( \tilde{\boldsymbol{x}} , \tilde{t} ; \boldsymbol{x}^{\prime} ,t_{0} \right) . \qquad \text{(10.19)}
```

We can break the interval $`[ t_{0} ,t ]`$ into $`N`$ equal time intervals of width

<a id="eq-10.20"></a>

```math
\Delta t = \frac{t - t_{0}}{N} , \qquad \text{(10.20)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec10.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 50]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p51" href="pdf/MIT8_321F17_lec10.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 51]</sup></a> <sup>Lecture 10 8.321 Quantum Theory I, Fall 2017</sup>

with endpoints

<a id="eq-10.21"></a>

```math
t_{0} <t_{1} < \cdots <t_{N} = t. \qquad \text{(10.21)}
```

Iterating the composition rule then gives us

<a id="eq-10.22"></a>

```math
K ( x_{N} ,t_{N} ; x_{0} ,t_{0} ) = \int \prod_{k = 1}^{N - 1} K ( x_{N} ,t_{N} ; x_{N - 1} ,t_{N - 1} ) \cdots K ( x_{2} ,t_{2} ; x_{1} ,t_{1} ) K ( x_{1} ,t_{1} ; x_{0} ,t_{0} ) . \qquad \text{(10.22)}
```

Feynman proposed that

<a id="eq-10.23"></a>

```math
K \left( x, t ; x^{\prime} ,t_{0}^{\prime} \right) = \int [ \mathcal{D} x ] e^{iS [ x ( t ) ] / \hbar} , \qquad \text{(10.23)}
```

where the right-hand side is a sum over all possible paths from $`( x^{\prime} ,t_{0} )`$ to $`( x,t )`$ (including those that do not satisfy the equations of motion), and $`S`$ is the classical action of the trajectory. Recall that in classical mechanics, the Lagrangian is given by

<a id="eq-10.24"></a>

```math
L = \frac{1}{2} m \dot{x}^{2} - V ( x ) , \qquad \text{(10.24)}
```

and the action is given by $`S = \int`$ d$`tL`$. (Here, we have assumed that the kinetic energy is of the form $`m \dot{x}`$<sup>2</sup>$`/ 2`$.) The classical trajectory between two spacetime points is obtained by extremizing this action, $`\frac{\delta S}{\delta x} = 0`$. This is known as the principle of least action. This requirement leads to the Euler–Lagrange equations

<a id="eq-10.25"></a>

```math
\frac{d}{d t} \left( \frac{\partial L}{\partial \dot{x}} \right) - \frac{\partial L}{\partial x} = 0 . \qquad \text{(10.25)}
```

For the Lagrangian given above, this gives Newton’s force law,

<a id="eq-10.26"></a>

```math
\frac{d^{2} x}{d t^{2}} = - \frac{\partial V}{\partial x} . \qquad \text{(10.26)}
```

Note that Feynman’s proposed expression for the propagator,

<a id="eq-10.27"></a>

```math
K \left( x, t ; x^{\prime} ,t_{0}^{\prime} \right) = \int [ \mathcal{D} x ] e^{iS [ x ( t ) ] / \hbar} , \qquad \text{(10.27)}
```

clearly satisfies the composition property. It also gives a very simple connection to classical mechanics: in the $`\hbar \to 0`$ limit, we expect the sum over paths is dominated by the path for which the phase is stationary (this is the stationary phase approximation, which we will discuss more thoroughly later), i.e., the path for which $`S`$ is extremized. Thus, Feynman’s path integral expression yields the principle of least action in the classical limit.


---

[← Lecture 9 Notes](10-lecture-9-notes.md) · [Contents](00-contents.md) · [Lecture 11 Notes →](12-lecture-11-notes.md)
