[← Problem Set 5](47-problem-set-5.md) · [Contents](00-contents.md) · [Problem Set 6 →](49-problem-set-6.md)

---

# Problem Set 5 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_05sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-5-solutions"></a>8.323 Problem Set 5 Solutions

**March 14, 2023**

</div>

<a id="question-1"></a>**Question 1: A Useful Formula, and the Path Integral in Phase Space (20 points)**<br>
(a) Derive the following equations:

<!-- pdf2md:fix \left\langle x_{i + 1} \middle| e^{- i \tfrac{\hat{p} 2}{2 m} \Delta t} e^{- i \Delta tV ( \hat{x} )} \middle| x_{i} \right\rangle = \int đ p_{i} \exp \left[ - i \Delta t \frac{p_{i}^{2}}{2 m} - i \Delta tV ( x_{i} ) + ip_{i} ( x_{i + 1} - x_{i} ) \right] -->

```math
\left\langle x_{i + 1} \middle| e^{- i \tfrac{\hat{p}^{2}}{2 m} \Delta t} e^{- i \Delta tV ( \hat{x} )} \middle| x_{i} \right\rangle = \int đ p_{i} \exp \left[ - i \Delta t \frac{p_{i}^{2}}{2 m} - i \Delta tV ( x_{i} ) + ip_{i} ( x_{i + 1} - x_{i} ) \right]
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** In the exponent p̂² had lost its square.

```math
= \sqrt{\frac{m}{2 \pi i \Delta t}} \exp \left[ \frac{im \Delta t}{2} \left( \frac{x_{i + 1} - x_{i}}{\Delta t} \right)^{2} - i \Delta tV ( x_{i} ) \right]
```

We start by deriving the first equation:

```math
\left\langle x_{i+1} \left| e^{-i\frac{\hat{p}^2}{2m}\Delta t} e^{-i\Delta t V(\hat{x})} \right| x_i \right\rangle = \int dp_i \langle x_{i+1} | e^{-i\frac{\hat{p}^2}{2m}\Delta t} | p_i \rangle \langle p_i | e^{-i\Delta t V(\hat{x})} | x_i \rangle
```

```math
= \int dp_i e^{-i\frac{p_i^2}{2m}\Delta t} e^{-i\Delta t V(x_i)} \langle x_{i+1} | p_i \rangle \langle p_i | x_i \rangle
```

<!-- pdf2md:fix = \int đ p_{i} e^{- i \tfrac{p \frac{2}{i}}{2 m} \Delta t} e^{- i \Delta tV ( x_{i} )} e^{ip_{i} x_{i + 1}} e^{- ip_{i} x_{i}} -->

```math
= \int đ p_{i} e^{- i \tfrac{p_{i}^{2}}{2 m} \Delta t} e^{- i \Delta tV ( x_{i} )} e^{ip_{i} x_{i + 1}} e^{- ip_{i} x_{i}}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** In the exponent pᵢ² had come out as a fraction.

```math
= \int đ p_{i} \exp \left[ - i \Delta t \frac{p_{i}^{2}}{2 m} - i \Delta tV ( x_{i} ) + ip_{i} ( x_{i + 1} - x_{i} ) \right]
```

To get the second equation from this, we complete the square and compute the Gaussian integral, or equivalently use the identity $`\int dxe^{- ax^{2} + bx} = \sqrt{\frac{\pi}{a}} e^{b^{2} / 4 a}`$. Hence,

```math
\left\langle x_{i+1} \left| e^{-i\frac{\hat{p}^2}{2m}\Delta t} e^{-i\Delta t V(\hat{x})} \right| x_i \right\rangle = \frac{1}{2\pi} \sqrt{\frac{2\pi m}{i\Delta t}} \exp\left[ -\frac{(x_{i+1} - x_i)^2}{2i\Delta t/m} \right] e^{-i\Delta t V(x_i)}
```

```math
= \sqrt{\frac{m}{2 \pi i \Delta t}} \exp \left[ \frac{im \Delta t}{2} \left( \frac{x_{i + 1} - x_{i}}{\Delta t} \right)^{2} - i \Delta tV ( x_{i} ) \right]
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Use the first equation in (a) to derive the following:

```math
\langle x_{a} ,t_{a} | x_{b} ,t_{b} \rangle = \int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) Dp ( t ) \exp \left[ i \int_{t^{\prime}}^{t} dt ( p \dot{x} - H ) \right]
```

The integration in this expression should be understood as

```math
\int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) Dp ( t ) = \lim_{N \to \infty} \int \frac{dp_{0}}{2 \pi} \int \frac{dx_{1} dp_{1}}{2 \pi} \cdots \int \frac{dx_{N - 1} dp_{N - 1}}{2 \pi}
```

where we again divide the interval $`[ t_{b} ,t_{a} ]`$ into $`N`$ segments, with $`t_{0} = t_{b} , t_{N} = t_{a}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_05sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_05sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

We denote the left-hand side of the equation in (a) by $`M_{i}`$. Now we do the same trick from class to derive the path-integral:

```math
\langle x_{a} ,t_{a} | x_{b} ,t_{b} \rangle = \langle x_{a} | e^{- i \hat{H} ( t_{a} - t_{b} )} | x_{b} \rangle = \langle x_{a} | ( e^{- i \hat{H} \Delta t} )^{N} | x_{b} \rangle
```

```math
= \int dx_{1} \cdots dx_{N - 1} \langle x_{a} | e^{- i \hat{H} \Delta t} | x_{N - 1} \rangle \langle x_{N - 1} |\cdots | x_{1} \rangle \langle x_{1} | e^{- i \hat{H} \Delta t} | x_{b} \rangle
```

```math
= \int dx_{1} \cdots dx_{N - 1} M_{N - 1} \cdots M_{0}
```

```math
= \int dx_{1} \cdots dx_{N - 1} đ p_{0} \cdots đ p_{N - 1} \prod_{i = 0}^{N - 1} \exp \left[ - i \Delta t \frac{p_{i}^{2}}{2 m} - i \Delta tV ( x_{i} ) + ip_{i} ( x_{i + 1} - x_{i} ) \right]
```

```math
= \int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) Dp ( t ) \exp \left[ i \sum_{i = 0}^{N - 1} \Delta t \left( p_{i} \frac{x_{i + 1} - x_{i}}{\Delta t} - \frac{p_{i}^{2}}{2 m} - V ( x_{i} ) \right) \right]
```

```math
= \int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) Dp ( t ) \exp \left[ i \int_{t_{b}}^{t_{a}} dt ( p \dot{x} - H ) \right]
```

In the second line we insert the identity $`N - 1`$ times, so that we can use the formula from (a) for each matrix element in the 4th line. In the 5th line the product of exponentials becomes a sum of exponents, which in the continuum case reduces to the integral in the last line.

<div align="right"><a href="pdf/mit8_323_s23_pset_05sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_05sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="question-2"></a>**Question 2: The Schrödinger Equation, Rederived (20 points)**<br>
The wavefunction $`\psi ( t,x )`$ for a system at time $`t`$ can be obtained from that at time $`t^{\prime}`$ by

```math
\psi ( t,x ) = \int dx^{\prime} K ( x,t ; x^{\prime} ,t^{\prime} ) \psi ( x^{\prime} ,t^{\prime} )
```

for the propagator given by

```math
K ( x,t ; x^{\prime} ,t^{\prime} ) = \langle x,t | x^{\prime} ,t^{\prime} \rangle = \int_{x ( t_{b} ) = x_{b}}^{x ( t_{a} ) = x_{a}} Dx ( t ) \exp \left[ i \int_{t^{\prime}}^{t} dtL ( \dot{x} ,x ) \right]
```

Show that $`\psi ( t,x )`$ satisfies the Schrödinger equation,

```math
i\partial_{t} \psi ( t,x ) = - \frac{1}{2 m} \partial_{x}^{2} \psi ( t,x ) + V ( x ) \psi ( t,x )
```

We therefore consider the wavefunction after an infinitesimal time step $`\delta t`$:

```math
\psi ( t + \delta t,x ) = \int dyK ( t + \delta t,x ; t,y ) \psi ( t,y )
```

Equating both sides of this equation to order $`\delta`$ will lead to the Schrödinger equation.

The left hand side is simple:

```math
\text{ LHS } = \psi ( t + \delta t,x ) = \psi ( t,x ) + \delta t\partial_{t} \psi ( t,x ) + \mathcal{O} ( \delta t^{2} )
```

To expand the right hand side, note for an infinitesimal $`\delta t`$ that the propagator $`K ( t + \delta t,x ; t,y )`$ can be written as a single infinitesimal time step:

```math
K ( t + \delta t,x ; t,y ) = \left( \frac{m}{2 \pi i\delta t} \right)^{1 / 2} \exp \left[ i\delta t \left( \frac{m}{2} \left( \frac{x - y}{\delta t} \right)^{2} - V ( y ) \right) \right]
```

Therefore we expand:

```math
\text{ RHS } = \int dyK ( t + \delta t,x ; t,y ) \psi ( t,y )
```

```math
= \left(\frac{m}{2\pi i \delta t}\right)^{1/2} \int dy e^{i\delta t \left(\frac{m}{2} \left(\frac{x-y}{\delta t}\right)^2 - V(y)\right)} \psi(t,y)
```

```math
= \left( \frac{m}{2 \pi i} \right)^{1 / 2} \int due^{i ( \tfrac{m}{2} u^{2} - \delta tV ( x + u \sqrt{\delta t} ) )} \psi ( t,x + u \sqrt{\delta t} )
```

```math
= \left( \frac{m}{2 \pi i} \right)^{1 / 2} \int due^{i \tfrac{m}{2} u^{2}} ( 1 - \delta tV ( x ) ) \left( \psi ( t,x ) + \sqrt{\delta t} \partial_{x} \psi ( t,x ) u + \frac{\delta t}{2} \partial^{2} x\psi ( t,u ) u^{2} \right) + \mathcal{O} ( \delta t^{2} )
```

```math
= \psi ( t,x ) + \delta t \left( - iV ( x ) \psi ( t,x ) + \frac{i}{2 m} \partial_{x}^{2} \psi ( t,x ) \right) + \mathcal{O} ( \delta t^{2} )
```

In the third line we have made the substitution $`u \sqrt{\delta t} = y - x`$, and in the 4th line we expand each term to order $`\delta t`$, neglecting higher order terms. In the subsequent line we perform the Gaussian integrals over $`u`$, noting that the order $`( \delta t )^{1 / 2}`$ term becauyse the integral is odd.

Setting the 2 sides equal, we have the Schrödinger equation as desired:

```math
i\partial_{t} \psi ( t,x ) = \left( - \frac{1}{2 m} \partial_{x}^{2} + V ( x ) \right) \psi ( t,x )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_05sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_05sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

<a id="question-3"></a>**Question 3: The Free Particle (20 points)**<br>
For a free particle, i.e. $`V ( x ) = 0`$, perform explicitly the integrals over $`x_{i} , i = 1 ,\dots ,N - 1`$ to show that

```math
K ( x_{a} ,t_{a} ; x_{b} ,t_{b} ) = \left( \frac{m}{2 \pi i ( t_{a} - t_{b} )} \right)^{1 / 2} \exp \left[ \frac{im ( x_{a} - x_{b} )^{2}}{2 ( t_{a} - t_{b} )} \right]
```

We evaluate the integrals in order, starting with the one over $`x_{1}`$. We denote $`x_{0} = x_{b}`$ and $`x_{N} = x_{a}`$.

```math
K ( x_{a} ,t_{a} ; x_{b} ,t_{b} ) = \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{N/ 2} \int dx_{1} \cdots dx_{N - 1} e^{i \tfrac{m}{2 \Delta t} ( ( x_{N} - x_{N - 1} )^{2} + \cdots + ( x_{2} - x_{1} )^{2} + ( x_{1} - x_{0} )^{2} )}
```

```math
= \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{N/ 2} \left( \frac{i\pi \Delta t}{m} \right)^{1 / 2} \int dx_{2} \cdots dx_{N - 1} e^{i \tfrac{m}{2 \Delta t} ( ( x_{N} - x_{N - 1} )^{2} + \cdots + ( x_{3} - x_{2} )^{2} + \tfrac{1}{2} ( x_{2} - x_{0} )^{2} )}
```

```math
= \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\tfrac{N - 1}{2}} \frac{1}{\sqrt{2}} \int dx_{2} \cdots dx_{N - 1} e^{i \tfrac{m}{2 \Delta t} ( ( x_{N} - x_{N - 1} )^{2} + \cdots + ( x_{3} - x_{2} )^{2} + \tfrac{1}{2} ( x_{2} - x_{0} )^{2} )}
```

```math
= \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\tfrac{N - 1}{2}} \frac{2}{\sqrt{2}} \left( \frac{i\pi \Delta t}{3 m} \right)^{1 / 2} \int dx_{3} \cdots dx_{N - 1} e^{i \tfrac{m}{2 \Delta t} ( ( x_{N} - x_{N - 1} )^{2} + \cdots + \tfrac{1}{3} ( x_{3} - x_{0} )^{2} )}
```

```math
= \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\tfrac{N - 2}{2}} \frac{1}{\sqrt{3}} \int dx_{3} \cdots dx_{N - 1} e^{i \tfrac{m}{2 \Delta t} ( ( x_{N} - x_{N - 1} )^{2} + \cdots + ( x_{4} - x_{3} )^{2} + \tfrac{1}{3} ( x_{3} - x_{0} )^{2} )}
```

```math
= \cdots = \lim_{N \to \infty} \left( \frac{m}{2 \pi iN \Delta t} \right)^{1 / 2} e^{i \tfrac{m}{2 N \Delta t} ( x_{a} - x_{b} )^{2}}
```

```math
= \sqrt{\frac{m}{2\pi i N(t_a - t_b)}} e^{i\frac{m}{2}\frac{(x_a - x_b)^2}{t_a - t_b}}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_05sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_05sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

<a id="question-4"></a>**Question 4: The Path Integral for a Free Particle, Revisited (20 points)**<br>
In this problem we evaluate the path integral for a free particle using a different method than Problem 3. For simplicity, take $`x_{a} = x_{b} = 0 ,t_{b} = 0 ,t_{a} = T`$. As discussed in class, $`K`$ is a Gaussian path-integral of form:

```math
K ( 0 ,T ; 0 , 0 ) = \int_{x ( 0 ) = 0}^{x ( T ) = 0} Dx ( t ) \exp \left[ \frac{i}{2} \int dtdt^{\prime} x ( t ) A ( t,t^{\prime} ) x ( t^{\prime} ) \right]
```

for some differential operator $`A`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Write down the explicit expression for $`A`$.

</div>

The action for a free particle is given by

```math
S [ x ( t ) ] = \int dt \frac{m}{2} \partial_{t} x\partial_{t} x = - \frac{m}{2} \int dtx\partial_{t}^{2} x = - \frac{m}{2} \int dtdt^{\prime} x ( t^{\prime} ) \delta ( t - t^{\prime} ) \partial_{t}^{2} x ( t )
```

```math
= \frac{1}{2} \int dtdt^{\prime} x ( t^{\prime} ) A ( t^{\prime} ,t ) x ( t ) , \quad A ( t^{\prime} ,t ) = - m\delta ( t - t^{\prime} ) \partial_{t}^{2}
```

Then, we write the propagator as

```math
K ( 0 ,T ; 0 , 0 ) = \int_{x ( 0 ) = 0}^{x ( T ) = 0} Dxe^{iS} = \int_{x ( 0 ) = 0}^{x ( T ) = 0} Dx \exp \left[ \frac{i}{2} \int_{0}^{T} dtdt^{\prime} x ( t^{\prime} ) A ( t^{\prime} ,t ) x ( t ) \right]
```

for the differential operator $`A ( t^{\prime} ,t ) = - m\delta ( t - t ) \partial_{t}^{2}`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find all the eigenvalues of $`A`$. Show that the determinant of $`A`$ can be written as

```math
\det A = \prod_{n = 1}^{\infty} m \frac{n^{2} \pi^{2}}{T^{2}}
```

</div>

The eigenvectors of a second order derivative operator are precisely exponentials, $`x ( t ) = f_{\lambda} ( t ) = e^{i\lambda t}`$. We further need our eigenvectors to satisfy the boundary conditions $`x ( 0 ) = x ( T ) = 0`$, since the endpoints of our trajectory are fixed. Hence, a complete set of eigenvectors are given by sine functions, with momenta integer multiples of $`\pi /T`$. Without loss of generality we can restrict to $`n> 0`$.

```math
f_{\lambda_{n}} ( t ) = \sqrt{\frac{2}{T}} \sin \left( \frac{n\pi t}{T} \right)
```

Furthermore,

```math
\int dtA ( t^{\prime} ,t ) f_{\lambda_{n}} ( t ) = - m \int dt\delta ( t - t^{\prime} ) \sqrt{\frac{2}{T}} \partial_{t}^{2} \sin \left( \frac{n\pi t}{T} \right) = m \frac{n^{2} \pi^{2}}{T^{2}} \sqrt{\frac{2}{T}} \sin \left( \frac{n\pi t}{T} \right) = \lambda_{n} f_{\lambda_{n}} ( t )
```

for the eigenvalue $`\lambda_{n} = m \tfrac{n^{2} \pi^{2}}{T^{2}}`$. In this basis $`A`$ is diagonal: $`A_{mn} = m \tfrac{n^{2} \pi^{2}}{T^{2}} \delta_{nm}`$. Finally, the determinant of an operator is obtained by multiplying all of its eigenvalues, giving us the desired expression:

```math
\det A = \prod_{n = 1}^{\infty} m \frac{n^{2} \pi^{2}}{T^{2}}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Since our propagator is Gaussian, it can be evaluated as

```math
K ( 0 ,T ; 0 , 0 ) = \frac{C}{\sqrt{\det A}}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_05sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_05sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

where $`C`$ is some constant. By comparing this equation with the solution to Problem 3, show that the consistency of the 2 approaches requires

```math
\frac{C}{\sqrt{\det A}} = \left( \frac{m}{2 \pi iT} \right)^{1 / 2}
```

</div>

We substitute $`x_{a} = x_{b} = 0 ,t_{a} = T,t_{b} = 0`$ into the result in Problem 3:

```math
K ( 0 ,T ; 0 , 0 ) = \left( \frac{m}{2 \pi iT} \right)^{1 / 2} \exp \left[ \frac{im 0^{2}}{2 T} \right] = \left( \frac{m}{2 \pi iT} \right)^{1 / 2}
```

It therefore follows immediately from our work in (b) that

```math
K ( 0 ,T ; 0 , 0 ) = \left( \frac{m}{2 \pi iT} \right)^{1 / 2} = \frac{C}{\sqrt{\det A}} = \frac{CT}{\pi \sqrt{m}} \prod_{n = 1}^{\infty} \frac{1}{n}
```


---

[← Problem Set 5](47-problem-set-5.md) · [Contents](00-contents.md) · [Problem Set 6 →](49-problem-set-6.md)
