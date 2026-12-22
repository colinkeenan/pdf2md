[← Problem Set 4](33-problem-set-4.md) · [Contents](00-contents.md) · [Problem Set 6 →](35-problem-set-6.md)

---

# Problem Set 5

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Pset5.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

## <a id="s-prob-set-5"></a>Prob Set 5

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>The Lagrangian of a charged particle in an electromagnetic field is $`\dot{x}`$

<a id="eq-1"></a>

```math
L ( \vec{x} , \dot{\vec{x}} ) = \frac{1}{2} m \dot{\vec{x}}^{2} - q\phi ( \vec{x} ) + \frac{q}{c} \vec{v} \cdot \vec{A} \qquad \text{(1)}
```

and classical action is $`S = dtL ( \vec{x} , \dot{\vec{x}} )`$. Here $`\phi , \vec{A}`$ are evaluated on the

```math
\int
```

particle trajectory.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that the least action path satisfies the Euler-Lagrange equations

<a id="eq-2"></a>

<!-- pdf2md:fix \frac{d}{dt} \frac{\partial L}{\partial \dot{\vec{x}}} - \frac{\partial L}{\partial \vec{x}} = 0 \qquad \text{(2)} -->

```math
\frac{d}{dt} \frac{\partial L}{\partial \dot{\vec{x}}} - \frac{\partial L}{\partial \vec{x}} = 0 \qquad \text{(2)}
```

Show explicitly that these lead to the familiar force law for a charged particle in an electromagnetic field.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Now specialize to the case of one dimension and zero magnetic field. For a free particle find the least action path connecting points $`x,t`$ and $`x^{\prime} ,t^{\prime}`$. Repeat for a particle moving in a linear potential $`\phi = - xE`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>For a free particle, write the propagator $`K ( x,t ; x^{\prime} ,t^{\prime} )`$ as

<a id="eq-3"></a>

```math
N ( t - t^{\prime} ) \exp \left( \frac{im ( x - x^{\prime} )^{2}}{2 \hbar ( t - t^{\prime} )} \right) \qquad \text{(3)}
```

From the composition law

<a id="eq-4"></a>

```math
\int d \tilde{x} K ( x,t ; \tilde{x} , \tilde{t} ) K ( \tilde{x} , \tilde{t} ; x^{\prime} ,t^{\prime} ) = K ( x,t ; x^{\prime} ,t^{\prime} ) , \quad t> \tilde{t} >t^{\prime} \qquad \text{(4)}
```

obtain a condition for $`N ( \tau )`$. Relate $`N ( \tau )`$ to $`N^{*} ( \tau )`$ (Hint: use unitarity). Find the most general solutions to those two equations. Is

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Pset5.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Pset5.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

$`N ( \tau )`$ completely determined? What other information can you use to determine $`N ( \tau )`$ (aside from the Schrodinger equation)?

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>There is a an important class of problems where the stationary phase approximation is a non-approximation, and yields an exact result for the path integral. This happens when the Lagragian is a quadratic polynomial of the position $`x`$ and velocity $`\dot{x}`$ . To prove this, consider the propagator

<a id="eq-5"></a>

```math
K ( x,t^{\prime} x^{\prime} ,t^{\prime} ) = \int [ \mathcal{D} x ( t ) ] \exp \left( \frac{iS [ x ( t ) ]}{\hbar} \right) \qquad \text{(5)}
```

An arbitrary path $`x ( t )`$ from $`x^{\prime} ,t^{\prime}`$ to $`x,t`$ can be expressed as a sum of the classical (_i.e_ least action) path $`x_{cl} ( t )`$ with the same end points and a displacement $`\delta x ( t )`$, as follows: $`x ( t ) = x_{cl} ( t ) + \delta x ( t )`$. Substituting this expression into the action, and noting that the terms in first order in $`\delta x ( t )`$ cancel (why?), bring Eqn. **??** to the form

<a id="eq-6"></a>

```math
K ( x,t ; x^{\prime} ,t^{\prime} ) = e \text{ xp } \left( \frac{iS [ x_{cl} ( t ) ]}{\hbar} \right) \int [ \mathcal{D} \delta x ( t ) ] \exp \left( \frac{iS [ \delta x ( t ) ]}{\hbar} \right) \qquad \text{(6)}
```

Crucially, only the prefactor $`\exp \left( \tfrac{iS [ x_{cl} ( t ) ]}{\hbar} \right)`$ depends on the end points $`x,x^{\prime}`$, since the path integral is taken over closed paths $`\delta x ( t^{\prime} ) = \delta x ( t ) = 0`$. Thus the full dependence on $`x,x^{\prime}`$ is captured by the stationary phase factor, giving the propagator of the form $`A ( t,t^{\prime} )`$ $`\exp \left( \tfrac{iS [ x_{cl} ( t ) ]}{\hbar} \right)`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Use this approach to obtain the propagator for a free particle.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that the propagator of a particle moving in a parabolic potential, with Lagrangian $`L = \tfrac{1}{2} m \dot{x}`$<sup>2</sup> $`- \tfrac{1}{2} m\omega^{2} x^{2}`$, is of the form

```math
K ( x,t ; x^{\prime} ,t^{\prime} ) = \left( \frac{m\omega}{2 \pi i \hbar \sin ( \omega ( t - t^{\prime} ) )} \right)^{1 / 2}
```

```math
\exp \left( \frac{im\omega}{2 \hbar \sin ( \omega ( t - t^{\prime} ) )} [ ( x^{2} + x^{\prime 2} ) \cos ( \omega ( t - t^{\prime} ) ) - 2 xx^{\prime} ] \right)
```

The time dependence of this expression is periodic, matching the periodicity of classical motion. Interestingly however the time dependence features two singularities per period, occurring when $`\sin ( \omega ( t - t^{\prime} ) ) = 0`$. Comment on the origin of this behavior.

```math
2
```

<div align="right"><a href="pdf/MIT8_321F17_Pset5.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/MIT8_321F17_Pset5.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a>

</div>

</div>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">4. </span>(a) Use the result for the propagator in Prob 3b to determine the energy eigenvalues of the simple harmonic oscillator, and show explicitly that you get the usual result $`E = \left( n + \tfrac{1}{2} \right) \hbar \omega`$ with $`n = 0 , 1 ,\dots \dots`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Derive the ground state wave function $`\psi_{0} ( x )`$ of the simple harmonic oscillator from the propagator. You will find it convenient to study the propagator in imaginary time by setting $`t = - i\beta`$ with $`\beta`$ real. Specifically consider $`K ( x,t = - i\beta ; x^{\prime} = x,t^{\prime} = 0 )`$. First show that the in limit $`\beta \to \infty`$ the sum over eigenstates in the expression for the propagator is dominated by the ground state. Apply this to the propagator of the oscillator to extract $`| \psi_{0} ( x ) |^{2}`$ and show that it agrees with the well known answer.

```math
3
```

</div>

</div>


---

[← Problem Set 4](33-problem-set-4.md) · [Contents](00-contents.md) · [Problem Set 6 →](35-problem-set-6.md)
