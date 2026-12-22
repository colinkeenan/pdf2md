[← Problem Set 4 Solutions](46-problem-set-4-solutions.md) · [Contents](00-contents.md) · [Problem Set 5 Solutions →](48-problem-set-5-solutions.md)

---

# Problem Set 5

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-5"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset05.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 5

Mar. 7, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 4.1 – 4.4

- Peskin & Schroeder Chap. 9.1–9.2

<a id="notes"></a>**Notes:**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>Path integral is a subject covered by graduate quantum mechanics class. In lectures I tried to give a self-contained exposition of the essential ideas, but have not time to be comprehensive. If you have not done path integral before you should consult standard quantum mechanics textbooks on this subject. A very nice, and detailed discussion of the formalism with many examples and applications is the classic book by _Feynman and Hibbs “Quantum Mechanics and Path Integrals.”_<br>
The problems in this pset are aimed to remind you of the subject (or familiarize it if you have not done it before).

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>For a non-relativistic particle moving in one-dimension with a Hamiltonian

<a id="eq-1"></a>

```math
H = \frac{p^{2}}{2 m} + V ( x ) \qquad \text{(1)}
```

we have, in the path integral formalism,

<a id="eq-2"></a>

```math
K ( x_{a} ,t_{a} ; x_{b} ,t_{b} ) = \langle x_{a} ,t_{a} | x_{b} ,t_{b} \rangle \qquad \text{(2)}
```

```math
= \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\tfrac{N}{2}} \int_{-\infty}^{\infty} dx_{1} \cdots dx_{N - 1} \exp \left[ i \Delta t \sum_{i = 0}^{N - 1} \left( \frac{m}{2} \left( \frac{x_{i + 1} - x_{i}}{\Delta t} \right)^{2} - V ( x_{i} ) \right) \right]
```

<a id="eq-3"></a>

```math
\equiv \int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) \exp \left[ i \int_{t^{\prime}}^{t} dtL ( \dot{x} ,x ) \right] \qquad \text{(3)}
```

where $`L = \tfrac{1}{2} m \dot{x}`$<sup>2</sup> $`- V ( x )`$ is the Lagrangian and $`N \Delta t = t_{a} - t_{b}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset05.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset05.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

**Problem Set 5**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**A useful formula and path integral in phase space (20 points)**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Derive equations (4) and (5) below.

<a id="eq-4"></a>

```math
\begin{aligned}
& \left\langle x_{i+1} \left| e^{-i\frac{\hat{p}^2}{2m}\Delta t} e^{-i\Delta t V(\hat{x})} \right| x_i \right\rangle \\ 
&\quad = \int \frac{dp_i}{2\pi} \exp \left[ -i\Delta t \frac{p_i^2}{2m} - i\Delta t V(x_i) + i p_i (x_{i+1} - x_i) \right]
\end{aligned} \qquad \text{(4)}
```

<a id="eq-5"></a>

```math
= \sqrt{\frac{m}{2 \pi i \Delta t}} \exp \left[ \frac{im \Delta t}{2} \left( \frac{x_{i + 1} - x_{i}}{\Delta t} \right)^{2} - i \Delta tV ( x_{i} ) \right] \qquad \text{(5)}
```

Equation (5) was used in lecture to derive (3).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Using (4) to derive an alternative expression of (2):

<a id="eq-6"></a>

```math
\langle x_{a} ,t_{a} | x_{b} ,t_{b} \rangle = \int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) Dp ( t ) \exp \left[ i \int_{t^{\prime}}^{t} dt ( p \dot{x} - H ) \right] . \qquad \text{(6)}
```

The integration $`\int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) Dp ( t )`$ in the above expression should be understood as

<a id="eq-7"></a>

```math
\int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) Dp ( t ) \equiv \lim_{N \to \infty} \int \frac{dp_{0}}{2 \pi} \int \frac{dx_{1} dp_{1}}{2 \pi} \cdots \int \frac{dx_{N - 1} dp_{N - 1}}{2 \pi} \qquad \text{(7)}
```

where we again divide the interval $`[ t^{\prime} ,t ]`$ into $`N`$ segments with $`t_{0} = t^{\prime} ,t_{N} = t`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Schrodinger equation rederived (20 points)**<br>
Using the propagator introduced in (3), the wave function $`\psi ( x,t )`$ for a system at time $`t`$ can be obtained from that at time $`t^{\prime}`$ by

<a id="eq-8"></a>

```math
\psi ( t,x ) = \int dx^{\prime} K ( x,t ; x^{\prime} ,t^{\prime} ) \psi ( x^{\prime} ,t^{\prime} ) . \qquad \text{(8)}
```

Show that $`\psi ( t,x )`$ satisfies the Schrodinger equation

<a id="eq-9"></a>

```math
i\partial_{t} \psi ( t,x ) = - \frac{1}{2 m} \partial_{x}^{2} \psi ( t,x ) + V ( x ) \psi ( t,x ) . \qquad \text{(9)}
```

**[Hint:]** We can write the wave function at time $`t + \delta t`$ from that at time $`t`$ by:

<a id="eq-10"></a>

```math
\psi ( t + \delta t,x ) = \int dyK ( t + \delta t,x ; t,y ) \psi ( t,y ) . \qquad \text{(10)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset05.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset05.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

With $`\delta t`$ small, $`K ( t + \delta t,x ; t,y )`$ can be written as a single infinitesimal step of (3), i.e.

<a id="eq-11"></a>

```math
K ( t + \delta t,x ; t,y ) = \left( \frac{m}{2 \pi i\delta t} \right)^{\tfrac{1}{2}} \exp \left[ i\delta t \left( \frac{m}{2} \left( \frac{x - y}{\delta t} \right)^{2} - V ( y ) \right) \right] . \qquad \text{(11)}
```

Proving (9) then amounts to a careful analysis of the $`\delta t \to 0`$ limit of the difference between (10) and $`\psi ( t,x )`$.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**Free particle (20 points)**<br>
For a free particle, i.e. $`V ( x ) = 0`$, perform explicitly the integrals over $`x_{i} ,i = 1 , \cdots N - 1`$ in (3) and show that

<a id="eq-12"></a>

```math
K ( x_{a} ,t_{a} ; x_{b} ,t_{b} ) = \left( \frac{m}{2 \pi i ( t_{a} - t_{b} )} \right)^{\tfrac{1}{2}} \exp \left[ \frac{im ( x_{a} - x_{b} )^{2}}{2 ( t_{a} - t_{b} )} \right] . \qquad \text{(12)}
```

**[Hint:]** First do the integral for $`x_{1}`$ and try to find a pattern.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**Path integral for a free particle revisited (20 points)**<br>
In this problem we evaluate the path integral for a free particle using a different method from Prob. 3. For simplicity we take $`x_{a} = x_{b} = 0`$ and $`t_{b} = 0`$ and $`t_{a} = T`$. As discussed in lecture $`K`$ is a Gaussian path integral of the form

<a id="eq-13"></a>

```math
K ( 0 ,T ; 0 , 0 ) = \int_{x ( 0 ) = 0}^{x ( T ) = 0} Dx ( t ) \exp \left[ \frac{i}{2} \int dtdt^{\prime} x ( t ) A ( t,t^{\prime} ) x ( t^{\prime} ) \right] \qquad \text{(13)}
```

for some differential operator $`A`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Write down the explicit expression for $`A`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find all the eigenvalues of $`A`$. Show that the determinant of $`A`$ can be written as

<a id="eq-14"></a>

<!-- pdf2md:fix \det A = \prod_{n = 1}^{\infty} m \frac{n^{2} \pi^{2}}{T^{2}} . \qquad \text{(14)} -->

```math
\det A = \prod_{n = 1}^{\infty} m \frac{n^{2} \pi^{2}}{T^{2}} . \qquad \text{(14)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Since (13) is Gaussian, it can be evaluated as

<a id="eq-15"></a>

```math
K ( 0 ,T ; 0 , 0 ) = \frac{C}{\sqrt{\det A}} \qquad \text{(15)}
```

where $`C`$ is some constant. By comparing the above equation with (12) show that consistency of the two approaches requires

<a id="eq-16"></a>

```math
\frac{C}{\sqrt{\det A}} = \left( \frac{m}{2 \pi iT} \right)^{\tfrac{1}{2}} \qquad \text{(16)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset05.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset05.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

i.e.

<a id="eq-17"></a>

```math
C \prod_{n = 1}^{\infty} \frac{T}{\sqrt{m} \pi} \frac{1}{n} = \left( \frac{m}{2 \pi iT} \right)^{\tfrac{1}{2}} . \qquad \text{(17)}
```

<a id="note"></a>**Note:** While the above equation looks rather bizarre, it can in fact be shown explicitly by discretizing the path integral as in the second line of (3), carefully calculating $`C`$, and then taking $`N \to \infty`$ (after discretizing, $`A`$ becomes a finite matrix).

</div>

</div>


---

[← Problem Set 4 Solutions](46-problem-set-4-solutions.md) · [Contents](00-contents.md) · [Problem Set 5 Solutions →](48-problem-set-5-solutions.md)
