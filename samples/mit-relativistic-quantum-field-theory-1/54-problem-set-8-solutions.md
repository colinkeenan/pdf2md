[← Problem Set 8](53-problem-set-8.md) · [Contents](00-contents.md) · [Problem Set 9 →](55-problem-set-9.md)

---

# Problem Set 8 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_08sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-8-solutions"></a>8.323 Problem Set 8 Solutions

**April 11, 2023**

</div>

<a id="question-1"></a>**Question 1: Proofs of Spinor Identities (21 points)**<br>
(a) From the definition

```math
\Lambda^{\mu}{}_{\nu} = \left( e^{- \tfrac{i}{2} \omega_{\rho \sigma} \mathcal{J}^{\rho \sigma}} \right)^{\mu}{}_{\nu} , \quad S ( \Lambda ) = e^{- \tfrac{i}{2} \omega_{\rho \sigma} \Sigma^{\rho \sigma}}
```

Prove the identity

```math
S ( \Lambda ) \gamma^{\mu} S^{- 1} ( \Lambda ) = ( \Lambda^{- 1} )^{\mu}{}_{\nu} \gamma^{\nu}
```

<a id="hint"></a>Hint: use the identity

```math
[ \Sigma^{\rho \sigma} ,\gamma^{\mu} ] = - ( \mathcal{J}^{\rho \sigma} )^{\mu}{}_{\nu} \gamma^{\nu}
```

By the Baker-Campbell-Hausdorff formula we have

```math
e^{A} Be^{- A} = \sum_{n = 0}^{\infty} \frac{1}{n !} L^{n} ( A,B ) , \quad L^{n} ( A,B ) : = \underbrace{[ A,\dots , [ A, [ A,B ] ] \dots ]}_{n \text{ times }}
```

We wish to use this with $`A = - \tfrac{i}{2} \omega_{\rho \sigma} \Sigma^{\rho \sigma}`$ and $`B = \gamma^{\mu}`$. Following the hint, we use the identity

```math
[ \Sigma^{\rho \sigma} ,\gamma^{\mu} ] = - ( \mathcal{J}^{\rho \sigma} )^{\mu}{}_{\nu} \gamma^{\nu}
```

We now compute

```math
L^{n} ( A,B ) = L^{n - 1} ( A, [ A,B ] ) = L^{n - 1} \left( A, \frac{i}{2} \omega_{\rho \sigma} ( \mathcal{J}^{\rho \sigma} )^{\mu}{}_{\nu} \gamma^{\nu} \right) = \frac{i}{2} \omega_{\rho \sigma} ( \mathcal{J}^{\rho \sigma} )^{\mu}{}_{\nu} L^{n - 1} ( A,\gamma^{\nu} )
```

```math
= \left[\frac{i}{2}\omega_{\rho\sigma}(\mathcal{J}^{\rho\sigma})^{\mu}_{\nu}\right] \left[\frac{i}{2}\omega_{\rho\sigma}(\mathcal{J}^{\rho\sigma})^{\nu}_{\lambda}\right] L^{n-2}(A,\gamma^{\lambda}) = \dots = \left[\left(\frac{i}{2}\omega_{\rho\sigma}\mathcal{J}^{\rho\sigma}\right)^{n}\right]^{\mu}_{\nu}\gamma^{\nu}
```

In the last expression the power is taken in Lorentz space, i.e. $`[ ( \omega \cdot \mathcal{J} )^{n} ]^{\mu}{}_{\nu} = ( \omega \cdot \mathcal{J} )^{\mu}{}_{\alpha} ( \omega \cdot \mathcal{J} )^{\alpha}{}_{\beta} \cdots ( \omega \cdot \mathcal{J} )^{\lambda}{}_{\nu}`$. Substituting this into the BCH formula, we have

```math
S(\Lambda)\gamma^{\mu}S^{-1}(\Lambda) = \sum_{n=0}^{\infty} \frac{1}{n!} \left[ \left( \frac{i}{2} \omega_{\rho\sigma} \mathcal{J}^{\rho\sigma} \right)^n \right]^{\mu}_{\nu} \gamma^{\nu} = \left( e^{+\frac{i}{2} \omega_{\rho\sigma} \mathcal{J}^{\rho\sigma}} \right)^{\mu}_{\nu} \gamma^{\nu} = (\Lambda^{-1})^{\mu}_{\nu} \gamma^{\nu}
```

(b) Prove the identity

```math
S^{\dagger} = - \gamma^{0} S^{- 1} \gamma^{0}
```

From the definition, we start with

```math
S ( \Lambda )^{\dagger} = \exp \left( \frac{i}{2} \omega_{\rho \sigma} \Sigma^{\rho \sigma \dagger} \right)
```

<div align="right"><a href="pdf/mit8_323_s23_pset_08sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_08sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>Now we use the conjugation of the gamma matrices, and (γ0)2 = −1.</sup>

```math
\Sigma^{\mu \nu \dagger} = - \frac{i}{4} [ \gamma^{\mu} ,\gamma^{\nu} ]^{\dagger} = - \frac{i}{4} [ \gamma^{\nu \dagger} ,\gamma^{\mu \dagger} ] = - \frac{i}{4} [ \gamma^{0} \gamma^{\nu} \gamma^{0} ,\gamma^{0} \gamma^{\mu} \gamma^{0} ] = - \frac{i}{4} \gamma^{0} [ \gamma^{\mu} ,\gamma^{\nu} ] \gamma^{0} = - \gamma^{0} \Sigma^{\mu \nu} \gamma^{0}
```

Substituting this in the exponential, we have

```math
S ( \Lambda )^{\dagger} = \exp \left( - \frac{i}{2} \omega_{\rho \sigma} \gamma^{0} \Sigma^{\rho \sigma} \gamma^{0} \right) = \sum_{n = 0}^{\infty} \frac{1}{n !} \left( - \frac{i}{2} \omega_{\rho \sigma} \gamma^{0} \Sigma^{\rho \sigma} \gamma^{0} \right)^{n}
```

```math
= \gamma^{0} \sum_{n = 0}^{\infty} \frac{1}{n !} \left( - \frac{i}{2} \omega_{\rho \sigma} \Sigma^{\rho \sigma} \right)^{n} ( - 1 )^{n - 1} \gamma^{0} = - \gamma^{0} \sum_{n = 0}^{\infty} \frac{1}{n !} \left( \frac{i}{2} \omega_{\rho \sigma} \Sigma^{\rho \sigma} \right)^{n} \gamma^{0} = - \gamma^{0} S^{- 1} ( \Lambda ) \gamma^{0}
```

In the third equality we use that $`( \gamma^{0} )^{2} = - 1`$ exactly $`n - 1`$ times to pick up a factor of $`( - 1 )^{n - 1}`$.

(c) From the Lorentz transformation of $`\psi`$, show that $`\bar{\psi} \psi`$ and $`\bar{\psi} \gamma^{\mu} \psi`$ transform as a scalar and vector. We know that under a Lorentz transformation,

```math
\psi_{\alpha} ( x ) \to \psi_{\alpha}^{\prime} ( x ) = S_{\alpha}{}^{\beta} ( \Lambda ) \psi_{\beta} ( \Lambda^{- 1} x ) = S ( \Lambda ) \psi ( \Lambda^{- 1} x )
```

Using the result from (b), the Dirac conjugate transforms as

```math
\bar{\psi} ( x ) \to \psi^{\prime \dagger} ( x ) \gamma^{0} = \psi^{\dagger} ( \Lambda^{- 1} x ) S ( \Lambda )^{\dagger} \gamma^{0} = \psi^{\dagger} ( \Lambda^{- 1} x ) ( - \gamma^{0} S ( \Lambda )^{- 1} \gamma^{0} ) \gamma^{0} = \bar{\psi} ( \Lambda^{- 1} x ) S ( \Lambda )^{- 1}
```

Now we can compute

```math
\bar{\psi} \psi ( x ) \to \bar{\psi} S ( \Lambda )^{- 1} S ( \Lambda ) \psi ( \Lambda^{- 1} x ) = \bar{\psi} \psi ( \Lambda^{- 1} x )
```

```math
\bar{\psi} \gamma^{\mu} \psi ( x ) \to \bar{\psi} S ( \Lambda )^{- 1} \gamma^{\mu} S ( \Lambda ) \psi ( \Lambda^{- 1} x ) = \bar{\psi} S ( \Lambda^{- 1} ) \gamma^{\mu} S^{- 1} ( \Lambda^{- 1} ) \psi ( \Lambda^{- 1} x ) = \Lambda^{\mu}{}_{\nu} \bar{\psi} \gamma^{\nu} \psi ( \Lambda^{- 1} x )
```

where in the last equality of the second line we use the result from (a). These are the transformation laws for a scalar and vector.

<div align="right"><a href="pdf/mit8_323_s23_pset_08sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_08sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="question-2"></a>**Question 2: More Spinor Identities (8 points)**<br>
Without using any explicit form uf $`u_{s}`$ and $`v_{s}`$, show either one of

```math
u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = 2 E\delta_{rs} , \quad v_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) = 2 E\delta_{rs}
```

In other words, show one of the following.

```math
u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = - \frac{iE}{m} \bar{u}_{r} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) , \quad v_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) = \frac{iE}{m} \bar{v}_{r} ( \mathbf{k} ) v_{s} ( \mathbf{k} )
```

The idea is to use the Dirac equation twice, once on $`u^{\dagger} ( \mathbf{k} )`$ (or $`v^{\dagger} ( \mathbf{k} )`$), and once on $`u ( \mathbf{k} )`$ (or $`v ( \mathbf{k} )`$).<br>
The Dirac equation, in all its forms, is given by

```math
mu_{s} ( \mathbf{k} ) = i {k\!\!\!/} u_{s} ( \mathbf{k} ) , \quad \bar{u}_{s} ( \mathbf{k} ) m = \bar{u}_{s} ( \mathbf{k} ) i {k\!\!\!/}
```

```math
mv_{s} ( \mathbf{k} ) = - i {k\!\!\!/} v_{s} ( \mathbf{k} ) , \quad \bar{v}_{s} ( \mathbf{k} ) m = - \bar{v}_{s} ( \mathbf{k} ) i {k\!\!\!/}
```

We thus compute:

```math
u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = - \frac{1}{2} \left( \bar{u}_{r} ( \mathbf{k} ) \gamma^{0} u_{s} ( \mathbf{k} ) + \bar{u}_{r} ( \mathbf{k} ) \gamma^{0} u_{s} ( \mathbf{k} ) \right) = - \frac{i}{2 m} \left( \bar{u}_{r} ( \mathbf{k} ) {k\!\!\!/} \gamma^{0} u_{s} ( \mathbf{k} ) + \bar{u}_{r} ( \mathbf{k} ) \gamma^{0} {k\!\!\!/} u_{s} ( \mathbf{k} ) \right)
```

```math
= - \frac{i}{2 m} \bar{u}_{r} ( \mathbf{k} ) k_{\mu} \{ \gamma^{\mu} ,\gamma^{0} \} u_{s} ( \mathbf{k} ) = \frac{ik_{0}}{m} \bar{u}_{r} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = - \frac{iE}{m} \bar{u}_{r} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = 2 E\delta_{rs}
```

```math
v_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) = + \frac{1}{2} \left( \bar{v}_{r} ( \mathbf{k} ) \gamma^{0} v_{s} ( \mathbf{k} ) + \bar{v}_{r} ( \mathbf{k} ) \gamma^{0} v_{s} ( \mathbf{k} ) \right) = + \frac{iE}{m} \bar{v}_{r} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) = 2 E\delta_{rs}
```

In the last step of both calculations we use the normalizations

```math
\bar{u}_{r} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = 2 im\delta_{rs} , \quad \bar{v}_{r} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) = - 2 im\delta_{rs}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_08sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_08sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

<a id="question-3"></a>**Question 3: Stress Tensor and Hamiltonian for the Dirac Theory. (21 points)**<br>
(a) The Dirac action is translationally invariant. Use the Noether procedure the construct the conserved

currents $`\Theta^{\mu \nu}`$, i.e. the energy-momentum tensor.

The ‘charge’ density $`\Theta`$<sup>00</sup> for time translation is the energy density. Show that $`\Theta`$<sup>00</sup> indeed coincides with the Hamiltonian density $`\mathcal{H}`$ derived in class, i.e.

```math
\Theta^{0 0} = \mathcal{H} = i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi
```

We begin with the Lagrangian density $`\mathcal{L} = - i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi`$.

The Noether current for a transformation is given by

```math
j^{\mu} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \Phi_{A} )} \delta \Phi_{A} - \mathcal{F}^{\mu} , \quad \delta \mathcal{L} = \partial_{\mu} \mathcal{F}^{\mu}
```

Under an spacetime transformation $`x^{\mu} \to x^{\mu} + \epsilon^{\mu}`$ the Lagrangian density transforms as $`\delta \mathcal{L} = - \epsilon^{\mu} \partial_{\mu} \mathcal{L}`$. The fields transform as $`\delta \psi = - \epsilon^{\mu} \partial_{\mu} \psi`$. Putting everything together, we have

```math
j^{\mu} = - i \bar{\psi} \gamma^{\mu} ( - \epsilon^{\nu} \partial_{\nu} \psi ) + \epsilon^{\mu} \mathcal{L} = \epsilon^{\nu} ( i \bar{\psi} \gamma^{\mu} \partial_{\nu} \psi - i \bar{\psi} \eta_{\nu \mu} ( {\partial\!\!\!/} - m ) \psi ) = i\epsilon_{\nu} \bar{\psi} ( \gamma^{\mu \nu} - \eta^{\mu \nu} ( {\partial\!\!\!/} - m ) ) \psi
```

We find that $`j^{\mu} = \epsilon_{\nu} \Theta^{\mu \nu}`$ for the stress-energy tensor

```math
\Theta^{\mu \nu} = i \bar{\psi} ( \gamma^{\mu} \partial^{\nu} - \eta^{\mu \nu} ( {\partial\!\!\!/} - m ) ) \psi
```

In particular, the energy density is

```math
\Theta^{0 0} = i \bar{\psi} ( \gamma^{0} \partial^{t} + ( {\partial\!\!\!/} - m ) ) \psi = i \bar{\psi} ( - \gamma^{0} \partial_{t} + \gamma^{0} \partial_{t} + \gamma^{i} \partial_{i} - m ) \psi = i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi = \mathcal{H}
```

(b) Show that using the Dirac equation, the Hamiltonian can be written as

```math
H = i \int d^{3} x\psi^{\dagger} \partial_{t} \psi
```

Express $`H`$ in terms of the operators $`a_{\mathbf{k}}^{s} , a_{\mathbf{k}}^{s \dagger} , c_{\mathbf{k}}^{s} , c_{\mathbf{k}}^{s \dagger}`$.

The Dirac equation tells us that

```math
0 = i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi = i \bar{\psi} ( \gamma^{0} \partial_{0} + \gamma^{i} \partial_{i} - m ) \psi \Longrightarrow \quad i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi = - i \bar{\psi} \gamma^{0} \partial_{0} \psi = i\psi^{\dagger} \partial_{t} \psi
```

Therefore,

```math
H = \int d^{3} x \Theta^{0 0} = \int d^{3} xi \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi = i \int d^{3} x\psi^{\dagger} \partial_{t} \psi
```

Now we substitute the mode expansion:

```math
\psi ( x ) = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left[ a_{\mathbf{k}}^{s} u_{s} ( \mathbf{k} ) e^{ik \cdot x} + c_{\mathbf{k}}^{s \dagger} v_{s} ( \mathbf{k} ) e^{- ik \cdot x} \right]
```

In terms of creation and annihilation operators, the Hamiltonian is thus

```math
H = i \int d^{3} \mathbf{x} \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \left[ a_{\mathbf{k}}^{r \dagger} u_{r}^{\dagger} ( \mathbf{k} ) e^{- ik \cdot x} + c_{\mathbf{k}}^{r} v_{r}^{\dagger} ( \mathbf{k} ) e^{ik \cdot x} \right] ( - ik_{0}^{\prime} ) \left[ a_{\mathbf{k}^{\prime}}^{s} u_{s} ( \mathbf{k}^{\prime} ) e^{ik^{\prime} \cdot x} - c_{\mathbf{k}^{\prime}}^{s \dagger} v_{s} ( \mathbf{k}^{\prime} ) e^{- ik^{\prime} \cdot x} \right]
```

```math
\begin{aligned} &= \int d^{3} \mathbf{x} \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} k_{0}^{\prime} \left[ a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}^{\prime}}^{s} u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k}^{\prime} ) e^{- i ( k - k^{\prime} ) \cdot x} - a_{\mathbf{k}}^{r \dagger} c_{\mathbf{k}^{\prime}}^{s \dagger} u_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k}^{\prime} ) e^{- i ( k + k^{\prime} ) \cdot x} \right. \\ & \quad \left. + c_{\mathbf{k}}^{r} a_{\mathbf{k}^{\prime}}^{s} v_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k}^{\prime} ) e^{i ( k + k^{\prime} ) \cdot x} - c_{\mathbf{k}}^{r} c_{\mathbf{k}^{\prime}}^{s \dagger} v_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k}^{\prime} ) e^{i ( k - k^{\prime} ) \cdot x} \right] \end{aligned}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{2} \left[ a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) - e^{2 i\omega_{\mathbf{k}} t} a_{\mathbf{k}}^{r \dagger} c_{- \mathbf{k}}^{s \dagger} u_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( - \mathbf{k} ) + e^{- 2 i\omega_{\mathbf{k}} t} c_{\mathbf{k}}^{r} a_{- \mathbf{k}}^{s} v_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( - \mathbf{k} ) - c_{\mathbf{k}}^{r} c_{\mathbf{k}}^{s \dagger} v_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) \right]
```

```math
= \frac{1}{2} \int đ^{3} \mathbf{k} \left[ a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) - c_{\mathbf{k}}^{r} c_{\mathbf{k}}^{s \dagger} v_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) \right]
```

```math
= \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} \left[ a_{\mathbf{k}}^{s \dagger} a_{\mathbf{k}}^{s} + c_{\mathbf{k}}^{s \dagger} c_{\mathbf{k}}^{s} - 2 ( 2 \pi )^{3} \delta^{( 3 )} ( 0 ) \right] = \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} ( N_{\mathbf{k}} + \bar{N}_{\mathbf{k}} ) + E_{0}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_08sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_08sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

In the third equality we integrate over $`x`$ to get a delta function in $`\mathbf{k}`$ and $`\mathbf{k}^{\prime}`$, and subsequently do the integral over $`\mathbf{k}^{\prime}`$. In the fourth equality we use the identities $`u_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( - \mathbf{k} ) = v_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( - \mathbf{k} ) = 0`$. In the fifth equality, we use $`\{ c_{\mathbf{k}}^{r} ,c_{\mathbf{k}^{\prime}}^{s \dagger} \} = \delta_{rs} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )`$ to move the $`c`$-creation operator to the left, and the normalization $`u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = v_{r}^{\dagger} ( \mathbf{k} ) v_{s} ( \mathbf{k} ) = 2 k^{0} \delta_{rs}`$. In the final equality, we identify

```math
N_{\mathbf{k}} = a_{\mathbf{k}}^{s \dagger} a_{\mathbf{k}}^{s} , \quad \bar{N}_{\mathbf{k}} = c_{\mathbf{k}}^{s \dagger} c_{\mathbf{k}}^{s} , \quad E_{0} = - \int d^{3} \mathbf{k} 2 \omega_{\mathbf{k}} \delta^{( 3 )} ( 0 )
```

(c) What is the vacuum energy density? Discuss the differences with that of a scalar.

The vacuum energy $`E_{0}^{\psi}`$ is identified in (b). To get the vacuum energy density $`\varepsilon_{0}^{\psi}`$, we use that $`\delta^{( 0 )} = \int d^{3} \mathbf{x} 1`$ and take the integrand:

```math
\varepsilon_{0}^{\psi} = - \int d^{3} \mathbf{k} 2 \omega_{\mathbf{k}} = - 4 \int d^{3} \mathbf{k} \frac{\omega_{\mathbf{k}}}{2}
```

We can compare this to a complex scalar field:

```math
\varepsilon_{0}^{\phi} = 2 \int d^{3} \mathbf{k} \frac{\omega_{\mathbf{k}}}{2}
```

A real scalar field has 2 degrees of freedom per momentum $`\mathbf{k}`$, each of which is a harmonic oscillator with negative vacuum energy $`\omega_{\mathbf{k}} / 2`$. A Dirac field has 4 degrees of freedom per momentum $`\mathbf{k} ( u_{1 , 2} , v_{1 , 2} )`$, each of which is a harmonic oscillator with positive vacuum energy $`- \omega_{\mathbf{k}} / 2`$. In particular, if we have 2 complex scalars for each Dirac fermion, then the vacuum energy is exactly zero.

<div align="right"><a href="pdf/mit8_323_s23_pset_08sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_08sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

<a id="question-4"></a>**Question 4: Angular Momentum Operators (30 points)**<br>
The Dirac action is Lorentz invariant.

(a) Write down an infinitesimal Lorentz transformation for $`\psi`$.

We consider an infinitesimal Lorentz transformation $`\Lambda^{\mu}{}_{\nu} = \delta^{\mu}{}_{\nu} - \tfrac{i}{2} \omega_{\rho \sigma} ( \mathcal{J}^{\rho \sigma} )^{\mu}{}_{\nu}`$.

A spinor and its conjugate transform as

```math
\delta \psi_{\alpha} ( x ) = \psi_{\alpha}^{\prime} ( x ) - \psi_{\alpha} ( x ) = S_{\alpha}{}^{\beta} ( \Lambda ) \psi_{\beta} ( \Lambda^{- 1} x ) - \psi_{\alpha} ( x )
```

```math
= \left( \delta_{\alpha}^{\beta} - \frac{i}{2} \omega_{\rho \sigma} ( \Sigma^{\rho \sigma} )_{\alpha}{}^{\beta} \right) \left( \psi_{\beta} ( x ) + \frac{i}{2} \omega_{\kappa \lambda} i ( \eta^{\kappa \mu} \delta_{\nu}^{\lambda} - \eta^{\lambda \mu} \delta_{\nu}^{\kappa} ) x_{\nu} \partial_{\mu} \psi_{\beta} ( x ) \right) - \psi_{\alpha} ( x )
```

```math
= - \omega_{\rho \sigma} \left( \frac{i}{2} ( \Sigma^{\rho \sigma} )_{\alpha}^{\beta} + \delta_{\alpha}^{\beta} x^{\sigma} \partial^{\rho} \right) \psi_{\beta} ( x )
```

```math
\delta \bar{\psi}_{\alpha} ( x ) = \bar{\psi}_{\alpha}^{\prime} ( x ) - \bar{\psi}_{\alpha} ( x ) = \bar{\psi}_{\beta} ( \Lambda^{- 1} x ) ( S^{- 1} ( \Lambda ) )^{\beta}{}_{\alpha} - \bar{\psi}_{\alpha} ( x )
```

```math
= \left( \bar{\psi}_{\beta} ( x ) + \frac{i}{2} \omega_{\kappa \lambda} i ( \eta^{\kappa \mu} \delta_{\nu}^{\lambda} - \eta^{\lambda \mu} \delta_{\nu}^{\kappa} ) \bar{\psi}_{\beta} ( x ) \overleftarrow{\partial}_{\mu} x_{\nu} \right) \left( \delta_{\alpha}^{\beta} + \frac{i}{2} \omega_{\rho \sigma} ( \Sigma^{\rho \sigma} )^{\beta}{}_{\alpha} \right) - \bar{\psi}_{\alpha} ( x )
```

```math
= - \omega_{\rho \sigma} \bar{\psi}_{\beta} ( x ) \left( - \frac{i}{2} ( \Sigma^{\rho \sigma} )^{\beta}{}_{\alpha} + \delta_{\alpha}^{\beta} \overleftarrow{\partial}^{\rho} x^{\sigma} \right)
```

(b) Use the Noether procedure to construct the conserved charges $`M^{\mu \nu}`$ for with Lorentz transformations, and show that $`M^{\mu \nu}`$ can be written in terms of a ‘spin’ part and ‘orbital angular momentum’ part,

```math
M^{\mu \nu} = S^{\mu \nu} + L^{\mu \nu}
```

Show that the orbital part $`L^{\mu \nu}`$ has the same form as that of a scalar

```math
L^{\mu \nu} = \int d^{3} x ( x^{\mu} \Theta^{0 \nu} - x^{\nu} \Theta^{0 \mu} )
```

Where $`\Theta^{\mu \nu}`$ is the energy-momentum tensor from 3(a). Show that the spin part $`S^{\mu \nu}`$ can be written as

```math
S^{\mu \nu} = - \int d^{3} x\psi^{\dagger} \Sigma^{\mu \nu} \psi
```

We start with $`\mathcal{L} = - i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi`$. Under the Lorentz transform in (a), $`\mathcal{L}`$ transforms as

```math
\delta \mathcal{L} = - i ( \delta \bar{\psi} ( {\partial\!\!\!/} - m ) \psi + \bar{\psi} ( {\partial\!\!\!/} - m ) \delta \psi )
```

```math
= i\omega_{\rho \sigma} \left[ \bar{\psi} \left( - \frac{i}{2} \Sigma^{\rho \sigma} + \overleftarrow{\partial}^{\rho} x^{\sigma} \right) ( {\partial\!\!\!/} - m ) \psi + \bar{\psi} ( {\partial\!\!\!/} - m ) \left( \frac{i}{2} \Sigma^{\rho \sigma} + x^{\sigma} \partial^{\rho} \right) \psi \right]
```

```math
= - \omega_{\rho \sigma} x^{\sigma} \partial^{\rho} \mathcal{L} + i\omega_{\rho \sigma} \bar{\psi} \gamma^{\sigma} \partial^{\rho} \psi + \frac{1}{2} \omega_{\rho \sigma} \bar{\psi} ( \Sigma^{\rho \sigma} {\partial\!\!\!/} - {\partial\!\!\!/} \Sigma^{\rho \sigma} ) \psi
```

```math
= - \omega_{\rho \sigma} x^{\sigma} \partial^{\rho} \mathcal{L} + i\omega_{\rho \sigma} \bar{\psi} \gamma^{\sigma} \partial^{\rho} \psi - \frac{1}{2} \omega_{\rho \sigma} ( \mathcal{J}^{\rho \sigma} )^{\kappa}{}_{\lambda} \bar{\psi} \gamma^{\lambda} \partial_{\kappa} \psi
```

```math
= - \omega_{\rho \sigma} x^{\sigma} \partial^{\rho} \mathcal{L} = - \omega_{\rho \sigma} \partial^{\rho} ( x^{\sigma} \mathcal{L} )
```

Note that in the third line, the second term comes from the product rule, in particular by $`{\partial\!\!\!/}`$ acting on the $`x^{\sigma}`$ of the previous expression. In the fourth line we use that $`[ \Sigma^{\rho \sigma} ,\gamma^{\mu} ] = - ( \mathcal{J}^{\rho \sigma} )^{\mu}{}_{\nu} \gamma^{\nu}`$. In the last line we use the explicit form of $`( \mathcal{J}^{\rho \sigma} )^{\mu}{}_{\nu}`$, and that $`\omega_{\rho \sigma}`$ is antisymmetric.

<div align="right"><a href="pdf/mit8_323_s23_pset_08sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset_08sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a> <sup>Therefore, the Noether current is:</sup>

```math
j^{\rho} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\rho} \Phi_{A} )} \delta \Phi_{A} - \mathcal{F}^{\rho} = - i \bar{\psi} \gamma^{\rho} \delta \psi + \omega^{\rho \sigma} x_{\sigma} \mathcal{L}
```

```math
\begin{aligned} &= \omega_{\mu \nu} \left( - \frac{1}{2} \bar{\psi} \gamma^{\rho} \Sigma^{\mu \nu} \psi + ix^{\nu} \bar{\psi} \gamma^{\rho} \partial^{\mu} \psi + \eta^{\mu \rho} x^{\nu} \mathcal{L} \right) \\ &= \omega_{\mu \nu} \left( - \frac{1}{2} \bar{\psi} \gamma^{\rho} \Sigma^{\mu \nu} \psi + \Theta^{\rho \mu} x^{\nu} \right) \end{aligned}
```

where we recall the energy-momentum tensor

```math
\Theta^{\mu \nu} = i \bar{\psi} ( \gamma^{\mu} \partial^{\nu} - \eta^{\mu \nu} ( {\partial\!\!\!/} - m ) ) \psi = i \bar{\psi} \gamma^{\mu} \partial^{\nu} \psi + \eta^{\mu \nu} \mathcal{L}
```

We have an independent Noether current for each independent component of $`\omega_{\mu \nu}`$, of which there are 6. Therefore, we can define $`j^{\rho} = - \tfrac{1}{2} \omega_{\mu \nu} J^{\rho \mu \nu}`$, for the conserved currents

```math
J^{\rho \mu \nu} = \frac{1}{2} \bar{\psi} \gamma^{\rho} \Sigma^{[ \mu \nu ]} \psi - \Theta^{\rho [ \mu} x^{\nu ]} = \bar{\psi} \gamma^{\rho} \Sigma^{\mu \nu} \psi + x^{\mu} \Theta^{\rho \nu} - x^{\nu} \Theta^{\rho \mu}
```

The Noether charges are

```math
M^{\mu \nu} = \int d^{3} xJ^{0 \mu \nu} = \int d^{3} x \left[ - \psi^{\dagger} \Sigma^{\mu \nu} \psi + x^{\mu} \Theta^{0 \nu} - x^{\nu} \Theta^{0 \mu} \right] = S^{\mu \nu} + L^{\mu \nu}
```

where we identify

```math
S^{\mu \nu} = - \int d^{3} x\psi^{\dagger} \Sigma^{\mu \nu} \psi , \quad L^{\mu \nu} = \int d^{3} x ( x^{\mu} \Theta^{0 \nu} - x^{\nu} \Theta^{0 \mu} )
```

Note that $`S^{\mu \nu}`$ and $`L^{\mu \nu}`$ are not separately conserved.

(c) Express the $`S^{\mu \nu}`$ in terms of the operators $`a_{\mathbf{k}}^{s} , a_{\mathbf{k}}^{s \dagger} , c_{\mathbf{k}}^{s} , c_{\mathbf{k}}^{s \dagger}`$.

We need the mode expansion

```math
\psi ( x ) = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left[ a_{\mathbf{k}}^{s} u_{s} ( \mathbf{k} ) e^{ik \cdot x} + c_{\mathbf{k}}^{s \dagger} v_{s} ( \mathbf{k} ) e^{- ik \cdot x} \right]
```

The process is straightforwards, very similar to 2(b). We substitute the mode expansion into $`S^{\mu \nu}`$, and expand to get 4 terms. We perform the integral over $`\mathbf{x}`$ to get a $`\delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )`$ or $`\delta^{( 3 )} ( \mathbf{k} + \mathbf{k}^{\prime} )`$ for each term, and perform the $`\mathbf{k}^{\prime}`$ integral to set $`\mathbf{k}^{\prime} = \mathbf{k}`$ for the $`u^{\dagger} \Sigma^{\mu \nu} u`$ and $`v^{\dagger} \Sigma^{\mu \nu} v`$ terms, and set $`\mathbf{k}^{\prime} = - \mathbf{k}`$ for the $`u^{\dagger} \Sigma^{\mu \nu} v`$ and $`v^{\dagger} \Sigma^{\mu \nu} u`$ terms. The result is

```math
\begin{aligned} S^{\mu \nu} &= - \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \left[ a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} u_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{\mu \nu} u_{s} ( \mathbf{k} ) + e^{2 i\omega_{\mathbf{k}} t} a_{\mathbf{k}}^{r \dagger} c_{- \mathbf{k}}^{s \dagger} u_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{\mu \nu} v_{s} ( - \mathbf{k} ) \right. \\ & \quad \left. + e^{- 2 i\omega_{\mathbf{k}} t} c_{\mathbf{k}}^{r} a_{- \mathbf{k}}^{s} v_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{\mu \nu} u_{s} ( - \mathbf{k} ) + c_{\mathbf{k}}^{r} c_{\mathbf{k}}^{s \dagger} v_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{\mu \nu} v_{s} ( \mathbf{k} ) \right] \end{aligned}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_08sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/mit8_323_s23_pset_08sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a>

(d) From the expression in (c) for $`S^{ij}`$, keep only the time-independent part, denoted $`\tilde{S}^{ij}`$. Define

```math
\mathbf{J}^{2} = \frac{1}{2} \tilde{S}^{ij} \tilde{S}_{ij}
```

Show that the one-particle states constructed by acting $`a_{\mathbf{k}}^{s \dagger}`$ and $`c_{\mathbf{k}}^{s \dagger}`$ with $`\mathbf{k} = 0`$ (i.e. in the rest frame) on the vacuum are eigenstates of $`\mathbf{J}`$<sup>2</sup> with eigenvalues corresponding to that of a spin-$`\frac{1}{2}`$ particle.<br>
We note that $`S^{\mu \nu}`$ has time-dependent terms. This is fine, since only the combination $`M^{\mu \nu} = S^{\mu \nu} + L^{\mu \nu}`$ is expected to be conserved. Thus in the analysis of angular momentum we may throw away these terms. We further normal order our operator by placing annihilation operators to the right, to get $`\tilde{S}^{\mu \nu}`$. The spatial components of this tensor are

```math
\tilde{S}^{ij} = - \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \left[ a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} u_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{\mu \nu} u_{s} ( \mathbf{k} ) - c_{\mathbf{k}}^{s \dagger} c_{\mathbf{k}}^{r} v_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{\mu \nu} v_{s} ( \mathbf{k} ) \right]
```

Note that the second term picks up a $`- 1`$ from normal ordering, because the operators are fermionic.

Now we compute the action of $`\mathbf{J}^{2} = \tfrac{1}{2} \tilde{S}^{ij} \tilde{S}_{ij}`$ on the 1-particle state $`a_{\mathbf{0}}^{t \dagger} | 0 \rangle`$.

<!-- pdf2md:fix \mathbf{J}^{2} a_{\mathbf{0}}^{t \dagger} | 0 \rangle = \frac{1}{2} \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \frac{đ^{3} \mathbf{k}^{\prime}}{2 \omega_{\mathbf{k}^{\prime}}} \left[ u_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{ij} u_{s} ( \mathbf{k} ) \right] \left[ u_{r^{\prime}}^{\dagger} ( \mathbf{k}^{\prime} ) \Sigma_{ij} u_{s^{\prime}} ( \mathbf{k}^{\prime} ) \right] a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} a_{\mathbf{k}^{\prime}}^{r^{\prime} \dagger} a_{\mathbf{k}^{\prime}}^{s^{\prime}} a_{\mathbf{0}}^{t \dagger} | 0 \rangle -->

```math
\mathbf{J}^{2} a_{\mathbf{0}}^{t \dagger} | 0 \rangle = \frac{1}{2} \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \frac{đ^{3} \mathbf{k}^{\prime}}{2 \omega_{\mathbf{k}^{\prime}}} \left[ u_{r}^{\dagger} ( \mathbf{k} ) \Sigma^{ij} u_{s} ( \mathbf{k} ) \right] \left[ u_{r^{\prime}}^{\dagger} ( \mathbf{k}^{\prime} ) \Sigma_{ij} u_{s^{\prime}} ( \mathbf{k}^{\prime} ) \right] a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} a_{\mathbf{k}^{\prime}}^{r^{\prime} \dagger} a_{\mathbf{k}^{\prime}}^{s^{\prime}} a_{\mathbf{0}}^{t \dagger} | 0 \rangle
```

```math
= \frac{1}{2} \frac{1}{( 2 \omega_{\mathbf{0}} )^{2}} u_{r}^{\dagger} ( \mathbf{0} ) \Sigma^{ij} u_{s} ( \mathbf{0} ) u_{s}^{\dagger} ( \mathbf{0} ) \Sigma_{ij} u_{t} ( \mathbf{0} ) a_{\mathbf{0}}^{r \dagger} | 0 \rangle
```

```math
= \frac{1}{8 m^{2}} u_{r}^{\dagger} ( \mathbf{0} ) \Sigma^{ij} \Sigma_{ij} [ u_{s} ( \mathbf{0} ) u_{s}^{\dagger} ( \mathbf{0} ) ] u_{t} ( \mathbf{0} ) a_{\mathbf{0}}^{r \dagger} | 0 \rangle
```

```math
= \frac{1}{8 m^{2}} u_{r}^{\dagger} ( \mathbf{0} ) \Sigma^{ij} \Sigma_{ij} u_{s} ( \mathbf{0} ) ( 2 m\delta_{st} ) a_{\mathbf{0}}^{r \dagger} | 0 \rangle = \frac{1}{4 m} u_{r}^{\dagger} ( \mathbf{0} ) \Sigma^{ij} \Sigma_{ij} u_{t} ( \mathbf{0} ) a_{\mathbf{0}}^{r \dagger} | 0 \rangle
```

```math
= \frac{1}{4 m} \frac{3}{2} u_{r}^{\dagger} ( \mathbf{0} ) u_{t} ( \mathbf{0} ) a_{\mathbf{0}}^{r \dagger} | 0 \rangle = \frac{3}{4} a_{\mathbf{0}}^{t \dagger} | 0 \rangle
```

In the first line, note that any terms containing $`c`$’s vanish, since the lowering operator anticommutes with $`a^{t \dagger}`$ to annihilate the vacuum. In the second line we use that

```math
a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} a_{\mathbf{k}^{\prime}}^{r^{\prime} \dagger} a_{\mathbf{k}^{\prime}}^{s^{\prime}} a_{\mathbf{0}}^{t \dagger} | 0 \rangle = \delta^{s^{\prime} t} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k}^{\prime} ) a_{\mathbf{k}}^{r \dagger} a_{\mathbf{k}}^{s} a_{\mathbf{k}^{\prime}}^{r^{\prime} \dagger} | 0 \rangle = \delta^{s^{\prime} t} \delta^{sr^{\prime}} ( 2 \pi )^{6} \delta^{( 3 )} ( \mathbf{k}^{\prime} ) \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) a_{\mathbf{k}}^{r \dagger} | 0 \rangle
```

In the third line we use that $`u_{s} ( \mathbf{0} ) u_{s}^{\dagger} ( \mathbf{0} ) = i ( i {k\!\!\!/} + m ) |_{\mathbf{k} = 0} = m ( i + \gamma^{0} )`$. Further noting that $`\{ \gamma^{0} ,\gamma^{i} \} = 0`$, we see that this commutes with $`\Sigma^{ij} = \tfrac{i}{4} [ \gamma^{i} ,\gamma^{j} ]`$. In the fourth line (and fifth line), we use the identity $`u_{r}^{\dagger} ( \mathbf{k} ) u_{s} ( \mathbf{k} ) = 2 E\delta_{rs}`$. Finally, in the fifth line we also use that

```math
\Sigma^{ij} \Sigma_{ij} = - \frac{1}{1 6} [ \gamma^{i} ,\gamma^{j} ] [ \gamma^{i} ,\gamma^{j} ] = - \frac{1}{8} ( \gamma^{i} \gamma^{j} \gamma^{i} \gamma^{j} - \gamma^{i} \gamma^{j} \gamma^{j} \gamma^{i} )
```

```math
= - \frac{1}{8} ( - ( \gamma^{i} \gamma^{i} )^{2} + 2 \gamma^{i} \gamma^{i} - 3 \gamma^{i} \gamma^{i} ) = - \frac{1}{8} ( - 9 + 6 - 9 ) = \frac{3}{2}
```

Therefore, we see that the one-particle state $`a_{\mathbf{0}}^{t \dagger} | 0 \rangle`$ is an eigenstate of $`\mathbf{J}`$<sup>2</sup> with eigenvalue $`s ( s + 1 ) = \tfrac{3}{4}`$, as expected from a spin-1/2 particle.

The calculation is almost identical with the one-particle state $`c_{\mathbf{0}}^{t \dagger} | 0 \rangle`$: one merely replaces $`a`$’s with $`c`$’s and $`u`$’s with $`v`$’s. The one difference is in the third line, where instead we need to use the identity $`v_{s} ( \mathbf{0} ) v_{s}^{\dagger} ( \mathbf{0} ) = i ( i {k\!\!\!/} - m ) |_{\mathbf{k} = 0} = m ( - i + \gamma^{0} )`$. However, this still commutes with $`\Sigma^{ij}`$, so the same proof follows through.


---

[← Problem Set 8](53-problem-set-8.md) · [Contents](00-contents.md) · [Problem Set 9 →](55-problem-set-9.md)
