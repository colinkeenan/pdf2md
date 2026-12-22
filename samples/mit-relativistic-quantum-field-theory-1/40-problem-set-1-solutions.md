[← Problem Set 1](39-problem-set-1.md) · [Contents](00-contents.md) · [Problem Set 2 →](41-problem-set-2.md)

---

# Problem Set 1 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_01sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-1-solutions"></a>8.323 Problem Set 1 Solutions

**February 15, 2023**

</div>

<a id="question-1"></a>**Question 1: Quantum harmonic oscillator in the Heisenberg picture (25 points)**<br>
Consider the Hamiltonian for a unit mass harmonic oscillator with frequency $`\omega`$,

```math
H = \frac{1}{2} ( \hat{p}^{2} + \omega^{2} \hat{x}^{2} )
```

In the Heisenberg picture $`\hat{p} ( t )`$ and $`\hat{x} ( t )`$ are dynamical variables which evolve with time. They obey the equal-time commutation relation

```math
[ \hat{x} ( t ) , \hat{p} ( t ) ] = i
```

Here and below we set $`\hbar = 1`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Obtain the Heisenberg evolution equations for $`\hat{x} ( t )`$ and $`\hat{p} ( t )`$.

</div>

We use Heisenberg’s equations of motion for $`\hat{x} ( t )`$ and $`\hat{p} ( t )`$:

```math
\frac{d \hat{x} ( t )}{dt} = i [ H, \hat{x} ( t ) ] \quad \frac{d \hat{p} ( t )}{dt} = i [ H, \hat{p} ( t ) ]
```

The right hand sides can be computed using $`H = \tfrac{1}{2}`$ ($`\hat{p}^{2} + \omega^{2} \hat{x}`$<sup>2</sup>), the commutator $`[ \hat{x} , \hat{p} ] = i`$, and the Heisenberg time evolution $`\mathcal{O} ( t ) = e^{iHt} \mathcal{O} e^{- iHt}`$. For instance:

```math
[ H, \hat{x} ( t ) ] = [ H,e^{iHt} \hat{x} e^{- iHt} ] = e^{iHt} [ H, \hat{x} ] e^{- iHt} = - ie^{iHt} \hat{p} e^{- iHt} = - i \hat{p} ( t )
```

Hence, we have:

```math
\frac{d \hat{x} ( t )}{dt} = \hat{p} ( t ) \quad \frac{d \hat{p} ( t )}{dt} = - \omega^{2} \hat{x} ( t )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Suppose the initial conditions at $`t = 0`$ are given by

```math
\hat{x} ( 0 ) = \hat{x} \quad \hat{p} ( 0 ) = \hat{p}
```

Find $`\hat{x} ( t )`$ and $`\hat{p} ( t )`$.

</div>

We can decouple the system by converting to second order equations:

```math
\ddot{\hat{x}} = -\omega^2 \hat{x}(t) \qquad \qquad \ddot{\hat{p}}(t) = -\omega^2 \hat{p}(t)
```

Solving with the initial conditions $`\hat{x} ( 0 ) = \hat{x}`$ and $`\hat{p} ( 0 ) = \hat{p}`$, we find

```math
\hat{x} ( t ) = \hat{x} \cos \omega t + \frac{1}{\omega} \hat{p} \sin \omega t \quad \hat{p} ( t ) = \hat{p} \cos \omega t - \omega \hat{x} \sin \omega t
```

<div align="right"><a href="pdf/mit8_323_s23_pset_01sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_01sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>(c) It is convenient to introduce operators ˆa(t) and ˆa†(t) defined by:</sup>

```math
\hat{x} ( t ) = \sqrt{\frac{1}{2 \omega}} ( \hat{a} ( t ) + \hat{a}^{\dagger} ( t ) ) , \quad \hat{p} ( t ) = - i \sqrt{\frac{\omega}{2}} ( \hat{a} ( t ) - \hat{a}^{\dagger} ( t ) )
```

Show that $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$ satisfy the equal-time commutation relation

```math
[ \hat{a} ( t ) , \hat{a}^{\dagger} ( t ) ] = 1
```

We solve for $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$ in terms of $`\hat{x} ( t )`$ and $`\hat{p} ( t )`$:

```math
\hat{a} ( t ) = \sqrt{\frac{\omega}{2}} \hat{x} ( t ) + i \sqrt{\frac{1}{2 \omega}} \hat{p} ( t ) , \quad \hat{a}^{\dagger} ( t ) = \sqrt{\frac{\omega}{2}} \hat{x} ( t ) - i \sqrt{\frac{1}{2 \omega}} \hat{p} ( t )
```

Using the commutation relations between position and momentum operators, we have

```math
[ \hat{a} ( t ) , \hat{a}^{\dagger} ( t ) ] = - \frac{i}{2} [ \hat{x} ( t ) , \hat{p} ( t ) ] + \frac{i}{2} [ \hat{p} ( t ) , \hat{x} ( t ) ] = 1
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Express the Hamiltonian in terms of $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$.

```math
H = H ( t ) = e^{iHt} He^{- iHt} = \frac{1}{2} ( \hat{p} ( t )^{2} + \omega^{2} \hat{x} ( t )^{2} )
```

```math
= \frac{\omega}{4} ( - ( \hat{a} ( t ) - \hat{a}^{\dagger} ( t ) )^{2} + ( \hat{a} ( t ) - \hat{a}^{\dagger} ( t ) )^{2} ) = \frac{\omega}{2} ( \hat{a} ( t ) \hat{a}^{\dagger} ( t ) + \hat{a}^{\dagger} ( t ) \hat{a} ( t ) )
```

```math
= \omega \left( \hat{a}^{\dagger} ( t ) \hat{a} ( t ) + \frac{1}{2} \right) = \omega \left( N ( t ) + \frac{1}{2} \right)
```

</div>

where in the last equality we define the number operator, $`N ( t ) = \hat{a}^{\dagger} ( t ) \hat{a} ( t )`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Obtain the Heisenberg equations for $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$.

</div>

Using the results in parts (c) and (d), we have

```math
\frac{d \hat{a} ( t )}{dt} = i [ H, \hat{a} ( t ) ] = i\omega [ \hat{a}^{\dagger} ( t ) \hat{a} ( t ) , \hat{a} ( t ) ] = - i\omega \hat{a} ( t )
```

```math
\frac{d \hat{a}^{\dagger} ( t )}{dt} = i [ H, \hat{a}^{\dagger} ( t ) ] = i\omega [ \hat{a}^{\dagger} ( t ) \hat{a} ( t ) , \hat{a}^{\dagger} ( t ) ] = i\omega \hat{a}^{\dagger} ( t )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(f) </span>Suppose the initial conditions at $`t = 0`$ are given by

```math
\hat{a} ( 0 ) = \hat{a} , \quad \hat{a}^{\dagger} ( 0 ) = \hat{a}^{\dagger}
```

Find $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$.

</div>

The equations in (e) are decoupled, and first-order linear. We immediately have

```math
\hat{a} ( t ) = \hat{a} e^{- i\omega t} , \quad \hat{a}^{\dagger} ( t ) = \hat{a}^{\dagger} e^{i\omega t}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(g) </span>Express $`\hat{x} ( t ) , \hat{p} ( t )`$, and the Hamiltonian $`H`$ in terms of $`\hat{a}`$ and $`\hat{a}^{\dagger}`$.

</div>

We substitute the expressions obtained in (f) into parts (c) and (d).

```math
\hat{x} ( t ) = \sqrt{\frac{1}{2 \omega}} ( \hat{a} e^{- i\omega t} + \hat{a}^{\dagger} e^{i\omega t} )
```

```math
\hat{p} ( t ) = - i \sqrt{\frac{\omega}{2}} ( \hat{a} e^{- i\omega t} - \hat{a}^{\dagger} e^{i\omega t} )
```

```math
H ( t ) = H = \omega ( \hat{a}^{\dagger} \hat{a} + \frac{1}{2} )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_01sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_01sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="question-2"></a>**Question 2: Lorentz transformations (15 points)**<br>
(a) Probe that the 4-dimensional $`\delta`$-function

```math
\delta^{( 4 )} ( p ) = \delta ( p^{0} ) \delta ( p^{1} ) \delta ( p^{2} ) \delta ( p^{3} )
```

is Lorentz invariant, i.e.

```math
\delta^{( 4 )} ( p ) = \delta^{( 4 )} ( \tilde{p} )
```

where $`\tilde{p}^{\mu}`$ is a Lorentz transformation of $`p^{\mu}`$.

We express the $`\delta`$-function in integral form, and use that $`p \cdot x`$ is a Lorentz scalar, i.e. $`\Lambda p \cdot \Lambda x = p \cdot x`$.

```math
\delta^{( 4 )} ( p ) = \frac{1}{( 2 \pi )^{4}} \int d^{4} xe^{ip \cdot x} = \frac{1}{( 2 \pi )^{4}} \int d^{4} xe^{i \Lambda p \cdot \Lambda x}
```

Now we make the change of variables $`\tilde{x} = \Lambda x`$. Note that $`d^{4} \tilde{x} = d^{4} x`$. To see this we use $`\Lambda^{T} \eta \Lambda = \eta`$, which implies 1 = $`\det ( \Lambda^{T} )`$ $`\det ( \Lambda ) = ( \det \Lambda )^{2}`$. Hence, the Jacobian $`J = | \det \Lambda | = 1`$. One thus has

```math
\delta^{( 4 )} ( p ) = \frac{1}{( 2 \pi )^{4}} \int d^{4} \tilde{x} e^{i \Lambda p \cdot \tilde{x}} = \frac{1}{( 2 \pi )^{4}} \int d^{4} xe^{i \Lambda p \cdot x} = \delta^{( 4 )} ( \Lambda p )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that

```math
\omega_{1} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} )
```

is Lorentz invariant, i.e.

```math
\omega_{1} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) = \omega_{1}^{\prime} \delta^{( 3 )} ( \vec{k}_{1}^{\prime} - \vec{k}_{2}^{\prime} )
```

Here $`\vec{k}_{1}`$ and $`\vec{k}_{2}`$ are respectively the spatial part of four-vectors $`k_{1}^{\mu} = ( \omega_{1} , \vec{k}_{1} )`$ and $`k_{2}^{\mu} = ( \omega_{2} , \vec{k}_{2} )`$ which satisfy the on-shell condition

```math
k_{1}^{2} + k_{2}^{2} = - m^{2}
```

and $`k_{1}^{\prime \mu} = ( \omega_{1}^{\prime} , \vec{k}_{1}^{\prime} ) , k_{2}^{\prime \mu} = ( \omega_{2}^{\prime} , \vec{k}_{2}^{\prime} )`$ are related to $`k_{1}^{\mu} , k_{2}^{\mu}`$ by the same Lorentz transformation.

</div>

We consider the expression $`\delta ( k^{2} + m^{2} )`$ which imposes the mass-shell constraint. We can simplify this using the $`\delta`$-function identity $`\delta ( f ( x ) ) = {}_{x_{i} s . t .} \sum_{f ( x_{i} ) = 0} \frac{1}{| f^{\prime} ( x_{i} ) |} \delta ( x - x_{i} )`$.

<a id="eq-1"></a>

```math
\delta ( k^{2} + m^{2} ) = \delta ( - k_{0}^{2} + \vec{k}^{2} + m^{2} ) = \frac{1}{2 | \omega_{\vec{k}} |} \left( \delta ( k_{0} -| \omega_{\vec{k}} | ) + \delta ( k_{0} + | \omega_{\vec{k}} | ) \right) \qquad \text{(1)}
```

We will assume $`\omega_{\vec{k}_{1}} ,\omega_{\vec{k}_{2}} > 0`$, as is the case for physical 4-momenta.

We can pick out the $`k_{1}^{0} = \omega_{\vec{k}_{1}}`$ enforcing $`\delta`$-function in (1) by multiplying both sides by $`\theta ( \omega_{\vec{k}_{1}} )`$.

<a id="eq-2"></a>

```math
\theta ( \omega_{\vec{k}_{1}} ) \delta ( k_{1}^{2} + m^{2} ) = \frac{1}{2 \omega_{\vec{k}_{1}}} \delta ( k_{1}^{0} - \omega_{\vec{k}_{1}} ) \theta ( \omega_{\vec{k}_{1}} ) = \frac{1}{2 \omega_{\vec{k}_{1}}} \delta ( k_{1}^{0} - \omega_{\vec{k}_{1}} ) \qquad \text{(2)}
```

Now we multiply both sides by $`\delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} )`$:

<a id="eq-3"></a>

<!-- pdf2md:fix \begin{aligned} \theta ( \omega_{\vec{k}_{1}} ) \delta ( k_{1}^{2} + m^{2} ) \cdot 2 \omega_{\vec{k}_{1}} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) &= \delta ( k_{1}^{0} - \omega_{\vec{k}_{1}} ) \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) \\ &= \delta ( k_{1}^{0} - \omega_{\vec{k}_{2}} ) \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) \\ &= \delta ( k_{1}^{0} - k_{2}^{0} ) \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) \\ \theta ( \omega_{\vec{k}_{1}} ) \delta ( k_{1}^{2} + m^{2} ) \cdot 2 \omega_{\vec{k}_{1}} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) &= \delta^{( 4 )} ( k_{1}^{\mu} - k_{2}^{\mu} ) \end{aligned} \qquad \text{(3)} -->

```math
\begin{aligned} \theta ( \omega_{\vec{k}_{1}} ) \delta ( k_{1}^{2} + m^{2} ) \cdot 2 \omega_{\vec{k}_{1}} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) &= \delta ( k_{1}^{0} - \omega_{\vec{k}_{1}} ) \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) \\ &= \delta ( k_{1}^{0} - \omega_{\vec{k}_{2}} ) \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) \\ &= \delta ( k_{1}^{0} - k_{2}^{0} ) \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) \\ \theta ( \omega_{\vec{k}_{1}} ) \delta ( k_{1}^{2} + m^{2} ) \cdot 2 \omega_{\vec{k}_{1}} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) &= \delta^{( 4 )} ( k_{1}^{\mu} - k_{2}^{\mu} ) \end{aligned} \qquad \text{(3)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_01sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_01sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

In the second equality, we use that the $`\delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} )`$ allows us to replace $`\omega_{\vec{k}_{1}}`$ with $`\omega_{\vec{k}_{2}}`$. For this step, it is crucial that $`\operatorname{sign} ( \omega_{\vec{k}_{1}} )`$ = $`\operatorname{sign} ( \omega_{\vec{k}_{2}} )`$, which is true since both are positive.

Finally, let us study (3). The right-hand side is Lorentz invariant by part (a). On the left-hand side, $`\delta ( k_{1}^{2} + m^{2} )`$ is Lorentz invariant since $`k_{1}^{2}`$ is a Lorentz scalar, and $`\theta ( \omega_{\vec{k}_{1}} )`$ is Lorentz invariant because the energy of a particle does not change under a (proper, orthochronous) Lorentz transformation. It then follows that $`\omega_{\vec{k}_{1}} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} )`$ is Lorentz invariant.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>For any function $`f ( k ) = f ( k^{0} ,k^{1} ,k^{2} ,k^{3} )`$, prove that

```math
\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( k ) , \quad \omega_{\vec{k}} = \sqrt{\vec{k}^{2} + m^{2}}
```

is Lorentz invariant, in the sense that

```math
\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( k ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( \tilde{k} )
```

where $`\tilde{k}^{\mu} = \Lambda^{\mu}{}_{\nu} k^{\nu}`$ is a Lorentz transformation of $`k^{\mu}`$.

</div>

Since the momentum is on the mass-shell, we write $`f ( k ) = f ( \omega_{\vec{k}} , \vec{k} )`$.

By introducing another $`\delta`$-function, we may write this expression as a integral over 4-dimensions:

<a id="eq-4"></a>

```math
\begin{aligned} \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( k ) &= \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( \omega_{\vec{k}} , \vec{k} ) = \frac{1}{( 2 \pi )^{3}} \int d^{4} k \frac{1}{2 \omega_{\vec{k}}} \delta ( k^{0} - \omega_{\vec{k}} ) f ( k^{0} , \vec{k} ) \\ &= \frac{1}{( 2 \pi )^{3}} \int d^{4} k\theta ( \omega_{\vec{k}} ) \delta ( k^{2} + m^{2} ) f ( k^{\mu} ) \end{aligned} \qquad \text{(4)}
```

where in the last equality we have used (2).

Now we make a change of variables, $`k = \Lambda k^{\prime}`$, for $`\Lambda`$ an arbitrary (proper, orthochronous) Lorentz transformation. In parts (a)-(b), we showed that $`d^{4} k = d^{4} k^{\prime} , \theta ( \omega_{\vec{k}} ) = \theta ( \omega_{\vec{k}^{\prime}} )`$, and $`\delta ( k^{2} + m^{2} ) = \delta ( k^{\prime 2} + m^{2} )`$. Hence,

```math
\frac{1}{( 2 \pi )^{3}} \int d^{4} k\theta ( \omega_{\vec{k}} ) \delta ( k^{2} + m^{2} ) f ( k^{\mu} ) = \frac{1}{( 2 \pi )^{3}} \int d^{4} k^{\prime} \theta ( \omega_{\vec{k}^{\prime}} ) \delta ( k^{\prime 2} + m^{2} ) f ( ( \Lambda k^{\prime} )^{\mu} )
```

```math
= \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( \Lambda k )
```

where the last equality is obtained using the reverse sequence of operations that led to (4).

Putting everything together, we have the desired result,

```math
\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( k ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( \Lambda k )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_01sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_01sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

<a id="question-3"></a>**Question 3: A complex scalar field (20 points)**<br>
Consider the field theory of a complex valued scalar field $`\phi ( x )`$ with action

```math
S = \int d^{4} x \left( - \partial_{\mu} \phi^{*} \partial^{\mu} \phi - V ( | \phi |^{2} ) \right) , \quad | \phi |^{2} = \phi^{*} \phi
```

One could either consider the real and imaginary parts of $`\phi`$, or $`\phi`$ and $`\phi^{*}`$ as independent dynamical variables. The latter is more convenient in most situations.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Check that the action is Lorentz invariant, and find the equations of motion.

</div>

A Lorentz transformation acts as $`\phi \to \phi^{\prime}`$, such that $`\phi^{\prime} ( x ) = \phi ( \Lambda^{- 1} x )`$. The action transforms as:

```math
S \to S^{\prime} = \int d^{4} x \left( - \partial_{\mu} \phi^{\prime *} ( x ) \partial^{\mu} \phi^{\prime} ( x ) - V ( | \phi^{\prime} ( x ) |^{2} ) \right)
```

```math
= \int d^{4} x \left( - \partial_{\mu} \phi^{*} ( \Lambda^{- 1} x ) \partial^{\mu} \phi ( \Lambda^{- 1} x ) - V ( | \phi ( \Lambda^{- 1} x ) |^{2} ) \right)
```

Now we make the change of variable $`x^{\prime} = \Lambda^{- 1} x`$. We showed in 2(a) that $`d^{4} x = d^{4} x^{\prime}`$. Furthermore, by the chain rule we have $`\partial_{\mu} = ( \Lambda^{- 1} )_{\mu}^{\nu} \partial_{\nu}^{\prime}`$. Here $`\partial_{\mu}`$ and $`\partial_{\mu}^{\prime}`$ denote differentiation with respect to $`x`$ and $`x^{\prime}`$.

```math
S^{\prime} = \int d^{4} x^{\prime} \left( - ( \Lambda^{- 1} )_{\mu}{}^{\nu} \partial_{\nu}^{\prime} \phi^{*} ( x^{\prime} ) ( \Lambda^{- 1} )^{\mu}{}_{\rho} \partial^{\prime \rho} \phi ( x^{\prime} ) - V ( | \phi ( x^{\prime} ) |^{2} \right)
```

```math
= \int d^{4} x^{\prime} \left( - \delta_{\rho}^{\nu} \partial_{\nu}^{\prime} \phi^{*} ( x^{\prime} ) \partial^{\prime \rho} \phi ( x^{\prime} ) - V ( | \phi ( x^{\prime} ) |^{2} \right)
```

```math
= \int d^{4} x^{\prime} \left( - \partial_{\nu}^{\prime} \phi^{*} ( x^{\prime} ) \partial^{\prime \nu} \phi ( x^{\prime} ) - V ( | \phi ( x^{\prime} ) |^{2} \right) = S
```

where in the second line we use

```math
( \Lambda^{- 1} )_{\mu}^{\nu} ( \Lambda^{- 1} )^{\mu}{}_{\rho} = ( ( \Lambda^{- 1} )^{T} )^{\nu}{}_{\mu} ( \Lambda^{- 1} )^{\mu}{}_{\rho} = ( \Lambda )^{\nu}{}_{\mu} ( \Lambda^{- 1} )^{\mu}{}_{\rho} = \delta_{\rho}^{\nu}
```

To find the equations of motion, we use the Euler-Lagrange equations, treating $`\phi`$ and $`\phi^{*}`$ as independent:

```math
\partial_{\mu} \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi )} = \frac{\partial \mathcal{L}}{\partial \phi} , \quad \partial_{\mu} \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi^{*} )} = \frac{\partial \mathcal{L}}{\partial \phi^{*}}
```

The left-hand side can be confusing to evaluate due to the contracted indices, so we do one calculation very explicitly:

```math
\partial_{\mu} \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi )} = \partial_{\mu} \left[ \frac{\partial}{\partial ( \partial_{\mu} \phi )} ( - \partial_{\nu} \phi^{*} \partial^{\nu} \phi ) \right] = \partial_{\mu} [ - \partial_{\nu} \phi^{*} \delta_{\mu}^{\nu} ] = - \partial^{2} \phi^{*}
```

Hence, the equations of motion are

```math
\partial^{2} \phi^{*} - V^{\prime} ( | \phi |^{2} ) \phi^{*} = 0 , \quad \partial^{2} \phi - V^{\prime} ( | \phi |^{2} ) \phi = 0
```

Note that these are conjugate equations, as expected.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find the canonical conjugate momenta for $`\phi`$ and $`\phi^{*}`$, and the Hamiltonian $`H`$.

</div>

We write the Lagrangian density as

```math
\mathcal{L} = \partial_{t} \phi^{*} \partial_{t} \phi - \vec{\nabla} \phi^{*} \cdot \vec{\nabla} \phi - V ( | \phi |^{2} )
```

The conjugate momenta are thus

```math
\pi : = \frac{\partial \mathcal{L}}{\partial ( \partial_{t} \phi )} = \partial_{t} \phi^{*} , \quad \pi^{*} : = \frac{\partial \mathcal{L}}{\partial ( \partial_{t} \phi^{*} )} = \partial_{t} \phi
```

<div align="right"><a href="pdf/mit8_323_s23_pset_01sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_01sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a> <sup>The Hamiltonian is given by</sup>

```math
H = \int d^{3} x ( \pi \partial_{t} \phi + \pi^{*} \partial_{t} \phi - \mathcal{L} ) = \int d^{3} x ( \pi^{*} \pi + \vec{\nabla} \phi^{*} \cdot \vec{\nabla} \phi + V ( | \phi |^{2} ) )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The action is invariant under the transformation

```math
\phi \to e^{i\alpha} \phi , \quad \phi^{*} \to e^{- i\alpha} \phi^{*}
```

for arbitrary constant $`\alpha`$. When $`\alpha`$ is small, i.e. for an infinitesimal transformation, this becomes

```math
\delta \phi = i\alpha \phi , \quad \delta \phi^{*} = - i\alpha \phi^{*}
```

</div>

Use Noether’s theorem to find the corresponding conserved current $`j^{\mu}`$ and conserved charge $`Q`$.<br>
By Noether’s theorem, the conserved current is given by

```math
j^{\mu} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \Phi_{a} )} \delta \Phi_{a} - \mathcal{F}^{\mu} , \quad \delta \mathcal{L} = \partial_{\mu} \mathcal{F}^{\mu}
```

In this case, $`\delta \phi = i\alpha \phi , \delta \phi^{*} = - i\alpha \phi^{*}`$, and $`\delta \mathcal{L} = 0`$. We find

```math
j^{\mu} = - \partial^{\mu} \phi^{*} ( i\alpha \phi ) - \partial^{\mu} \phi ( - i\alpha \phi^{*} ) = i\alpha ( \phi^{*} \partial^{\mu} \phi - \phi \partial^{\mu} \phi^{*} )
```

One may remove the proportionality constant if desired, to get

```math
j^{\mu} = \phi^{*} \partial^{\mu} \phi - \phi \partial^{\mu} \phi^{*}
```

The corresponding charge is then

```math
Q = \int d^{3} xj^{0} = \int d^{3} x ( \phi^{*} \partial_{t} \phi - \phi \partial_{t} \phi^{*} )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Use the equations of motion from part (a) to verify directly that $`j^{\mu}`$ is conserved.

</div>

We compute:

```math
\partial_{\mu} j^{\mu} = \partial_{\mu} ( \phi^{*} \partial^{\mu} \phi - \phi \partial^{\mu} \phi^{*} ) = \phi^{*} \partial^{2} \phi - \phi \partial^{2} \phi^{*}
```

```math
= V^{\prime} ( | \phi |^{2} ) \phi^{*} \phi - V^{\prime} ( | \phi |^{2} ) \phi^{*} \phi = 0
```

where in the second line we use the equations of motion from part (a).

<div align="right"><a href="pdf/mit8_323_s23_pset_01sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset_01sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a>

<a id="question-4"></a>**Question 4: The energy-momentum tensor (20 points)**<br>
In this problem we work out the energy-momentum tensor of the complex scalar theory in [Question 3](#question-3).

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Under a spacetime translation

```math
x^{\mu} \to x^{\prime \mu} = x^{\mu} + a^{\mu}
```

a scalar field transforms as

```math
\phi^{\prime} ( x^{\prime} ) = \phi ( x )
```

Show that the action is invariant under the transformation $`\phi ( x ) \to \phi^{\prime} ( x )`$.

</div>

Under the transformation, the scalar field satisfies $`\phi^{\prime} ( x ) = \phi ( x - a )`$. The action transforms as:

```math
S \to S^{\prime} = \int d^{4} x \left( - \partial_{\mu} \phi^{\prime *} ( x ) \partial^{\mu} \phi^{\prime} ( x ) - V ( | \phi^{\prime} ( x ) |^{2} ) \right)
```

```math
= \int d^{4} x \left( - \partial_{\mu} \phi^{*} ( x - a ) \partial^{\mu} \phi ( x - a ) - V ( | \phi ( x - a ) |^{2} ) \right)
```

```math
= \int d^{4} x \left( - \partial_{\mu} \phi^{*} ( x ) \partial^{\mu} \phi ( x ) - V ( | \phi ( x ) |^{2} ) \right) = S
```

where in the last line we change variables from $`x^{\mu} \to x^{\mu} + a^{\mu}`$, which does not change the integration measure.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Write down the transformation of the scalar fields $`\phi`$ and $`\phi^{*}`$ for an infinitesimal translation, and use Noether’s theorem to find the corresponding conserved currents $`T^{\mu \nu}`$.

</div>

An infinitesimal translation acts on the fields as:

```math
\delta \phi = \phi^{\prime} ( x ) - \phi ( x ) = \phi ( x - a ) - \phi ( x ) = - a^{\mu} \partial_{\mu} \phi ( x )
```

```math
\delta \phi^{*} = \phi^{\prime *} ( x ) - \phi^{*} ( x ) = \phi^{*} ( x - a ) - \phi^{*} ( x ) = - a^{\mu} \partial_{\mu} \phi^{*} ( x )
```

We also need the change in the Lagrangian density under translations:

```math
\delta \mathcal{L} = \mathcal{L}^{\prime} - \mathcal{L} = - \partial_{\nu} ( \phi^{*} ( x ) - a^{\mu} \partial_{\mu} \phi^{*} ( x ) ) \partial^{\nu} ( \phi ( x ) - a^{\mu} \partial_{\mu} \phi ( x ) )
```

```math
- V \left( ( \phi^{*} ( x ) - a^{\mu} \partial_{\mu} \phi^{*} ( x ) ) ( \phi ( x ) - a^{\mu} \partial_{\mu} \phi ( x ) ) \right) - \mathcal{L}
```

```math
= a^{\mu} ( \partial_{\nu} \partial_{\mu} \phi^{*} ( x ) \partial^{\nu} \phi ( x ) + \partial_{\nu} \phi^{*} ( x ) \partial^{\nu} \partial_{\mu} \phi ( x ) ) + a^{\mu} V^{\prime} ( \phi^{*} \phi ) \left( \partial_{\mu} \phi^{*} \phi + \phi^{*} \partial_{\mu} \phi \right) + \mathcal{O} ( a^{\mu} a^{\nu} )
```

```math
= - a^{\mu} \partial_{\mu} \mathcal{L} = a_{\mu} \partial_{\nu} ( - \eta^{\mu \nu} \mathcal{L} ) : = ( a_{\mu} \partial_{\nu} ) \mathcal{F}^{\mu \nu}
```

The translations are parameterized by a 4-vector $`a^{\mu}`$, and we have a Noether current (itself a 4-vector) for each. Hence, we can encode the conserved currents from translations into a rank-2 tensor, $`T^{\mu \nu}`$. In the following, we let the first index pick out the direction of the translation $`a^{\mu}`$.

The Noether current is

```math
T^{\mu \nu} : = ( j^{\mu} )^{\nu} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\nu} \phi )} ( \delta \phi )^{\mu} + \frac{\partial \mathcal{L}}{\partial ( \partial_{\nu} \phi^{*} )} ( \delta \phi^{*} )^{\mu} - \mathcal{F}^{\mu \nu}
```

```math
= - \partial^{\nu} \phi^{*} ( - \partial^{\mu} \phi ) - \partial^{\nu} \phi ( - \partial^{\mu} \phi^{*} ) + \eta^{\mu \nu} \mathcal{L}
```

```math
= \partial^{\mu} \phi^{*} \partial^{\nu} \phi + \partial^{\nu} \phi^{*} \partial^{\mu} \phi - \eta^{\mu \nu} \left( \partial_{\rho} \phi^{*} \partial^{\rho} \phi + V ( | \phi |^{2} ) \right)
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The conserved charge for a time translation

```math
H = \int d^{3} xT^{0 0}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_01sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/mit8_323_s23_pset_01sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a>

should be identified with the total energy of the system, while that for a spatial translation

```math
P^{i} = \int d^{3} xT^{0 i}
```

is identified with the total momentum. Thus $`T^{\mu \nu}`$ is referred to as the energy-momentum tensor. Write down the explict expressions for $`H`$ and $`P^{i}`$. Compare $`H`$ obtained here with the Hamiltonian in problem 3(b).

</div>

We compute:

```math
H = \int d^{3} xT^{0 0} = \int d^{3} x \left( 2 \partial^{t} \phi^{*} \partial^{t} \phi + ( - \partial^{t} \phi^{*} \partial^{t} \phi + \vec{\nabla} \phi^{*} \cdot \vec{\nabla} \phi + V ( | \phi |^{2} ) ) \right)
```

<!-- pdf2md:fix = \int d^{3} x \left( \partial_{t} \phi^{*} \partial_{t} \phi + \vec{\nabla} \phi^{*} \cdot \vec{\nabla} \phi + V ( | \phi |^{2} ) ) \right) -->

```math
= \int d^{3} x \left( \partial_{t} \phi^{*} \partial_{t} \phi + \vec{\nabla} \phi^{*} \cdot \vec{\nabla} \phi + V ( | \phi |^{2} ) ) \right)
```

```math
P^{i} = \int d^{3} xT^{0 i} = \int d^{3} x \left( \partial^{t} \phi^{*} \partial^{i} \phi + \partial^{i} \phi^{*} \partial^{t} \phi \right) = - \int d^{3} x ( \partial_{t} \phi^{*} \partial_{i} \phi + \partial_{i} \phi^{*} \partial_{t} \phi )
```

The expression for the Hamiltonian is equal to the Hamiltonian obtained in problem 3(b).

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Use the equations of motion of problem 3(a) to verify directly that $`T^{\mu \nu}`$ is conserved.

</div>

Recall that the first index of $`T^{\mu \nu}`$ picks out the direction of the translation $`a^{\mu}`$, so formally Noether conservation should tell us $`\partial_{\nu} T^{\mu \nu} = 0`$. However, from part (c) it can be seen that $`T^{\mu \nu}`$ is symmetric, so we can contract the derivative with respect to either index.

We compute:

```math
\partial_{\mu} T^{\mu \nu} = \partial_{\mu} ( \partial^{\mu} \phi^{*} \partial^{\nu} \phi + \partial^{\nu} \phi^{*} \partial^{\mu} \phi ) - \partial^{\nu} ( \partial_{\rho} \phi^{*} \partial^{\rho} \phi ) - \partial^{\nu} V ( | \phi |^{2} )
```

```math
= \partial^{2} \phi^{*} \partial^{\nu} \phi + \partial^{\nu} \phi^{*} \partial^{2} \phi - \partial^{\nu} V ( | \phi |^{2} )
```

```math
= \phi^{*} \partial^{\nu} \phi V^{\prime} ( | \phi |^{2} ) + \phi \partial^{\nu} \phi^{*} V^{\prime} ( | \phi |^{2} ) - \phi^{*} \partial^{\nu} \phi V^{\prime} ( | \phi |^{2} ) - \phi \partial^{\nu} \phi^{*} V^{\prime} ( | \phi |^{2} ) = 0
```

where we use the equations of motion in the 3rd equality. Thus the Noether currents are conserved.


---

[← Problem Set 1](39-problem-set-1.md) · [Contents](00-contents.md) · [Problem Set 2 →](41-problem-set-2.md)
