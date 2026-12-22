[← Problem Set 6](35-problem-set-6.md) · [Contents](00-contents.md) · [Problem Set 8 →](37-problem-set-8.md)

---

# Problem Set 7

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Pset7.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

## <a id="s-prob-set-7"></a>Prob Set 7

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>For a particle of charge $`e`$ and mass $`m`$ moving in two dimensions in a uniform perpendicular magnetic field $`\vec{B} = B \hat{z}`$, we obtained the Landau level spectrum in two different ways in class. Here you will obtain it in a third way. Represent the magnetic field in terms of a vector potential in the “symmetric” gauge:

<a id="eq-1"></a>

```math
A_{x} = - \frac{By}{2} ,A_{y} = \frac{Bx}{2} \qquad \text{(1)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Check by taking the curl that this vector potential indeed corresponds to the magnetic field $`\vec{B} = B \hat{z}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Solve for the distinct energy eigenvalues by relating the Hamiltonian to that of a 2$`d`$ simple harmonic oscillator.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>In the lowest Landau level, obtain the form of the energy eigenfunctions. You will find it convenient to work with the complex coordinates $`z = x + iy`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>**Optional: Not for credit**<br>
For a two dimensional disc of radius $`R`$, argue how to recover the known answer for the degeneracy of the ground state.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>Consider the Landau level problem for two dimensional particles with a dispersion $`\epsilon ( p ) = \tfrac{p^{2}}{2 m} + \lambda p^{4}`$ with $`\lambda > 0`$. The detailed energy level structure will be different from that with the usual quadratic dispersion, and you need not determine it. This question is instead about the Landau level degeneracy. Show that the degeneracy of each allowed energy level is given by the same answer as at $`\lambda = 0`$.

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Pset7.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Pset7.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>A particle of charge $`e`$ and mass $`m`$ moves in a uniform magnetic field $`\vec{B} = B \hat{z}`$ and a uniform perpendicular electric field $`\vec{E} = \mathcal{E} \hat{x}`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Write the Hamiltonian for this system. For convenience in the calculations below use the Landau gauge $`A_{x} = 0 ,A_{y} = Bx,A_{z} = 0`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that the canonical momenta $`p_{z} ,p_{y}`$ are conserved.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>If $`\mathcal{E} = 0`$ we get Landau levels. When $`\mathcal{E} \neq 0`$ find the exact eigenenergies. What happens to the Landau levels?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>For each eigenstate with energy $`E`$, evaluate the velocities $`v_{z} = \tfrac{\partial E}{\partial p_{z}}`$

```math
\text{ and } v_{y} = \tfrac{\partial E}{\partial p_{y}} .
```

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>Consider two particles - one with charge +$`q`$ and the other with charge $`- q`$ - moving in a uniform magnetic field in two dimensions. The Hamiltonian is

<a id="eq-2"></a>

```math
H = \frac{\vec{\Pi}_{1}^{2}}{2 m} + \frac{\vec{\Pi}_{2}^{2}}{2 m} + V ( \vec{x}_{1} - \vec{x}_{2} ) \qquad \text{(2)}
```

Here $`\vec{\Pi}_{1} = \vec{p}_{1} - q \vec{A} ( \vec{x}_{1} ) , \vec{\Pi}_{2} = \vec{p}_{2} + q \vec{A} ( \vec{x}_{2} )`$ are the kinematic momenta of the two particles. $`\vec{A}`$ is the vector potential corresponding to the uniform magnetic field $`\vec{B} = B \hat{z}`$, and $`\vec{x}_{1 , 2}`$ are the coordinates of the two particles. $`V`$ is an attractive interaction between the two particles which you can take to have a harmonic form:

<a id="eq-3"></a>

```math
V ( \vec{x}_{1} - \vec{x}_{2} ) = \frac{k}{2} | \vec{x}_{1} - \vec{x}_{2} |^{2} \qquad \text{(3)}
```

Below you will consider this problem in center-of-mass $`\vec{R} = \tfrac{\vec{x}_{1} + \vec{x}_{2}}{2}`$, and relative coordinates $`\vec{x} = \vec{x}_{1} - \vec{x}_{2}`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Define the two momenta

<a id="eq-4"></a>

```math
\vec{Q} = \vec{\Pi}_{1} + \vec{\Pi}_{2} - q \vec{x} \times \vec{B} \qquad \text{(4)}
```

<a id="eq-5"></a>

```math
\vec{p} = \frac{\vec{\Pi}_{1} - \vec{\Pi}_{2}}{2} \qquad \text{(5)}
```

Show that the pairs $`( R, \hbar \vec{Q} )`$ and $`( \vec{x} , \vec{p} )`$ are canonically conjugate. Check also that $`[ Q_{i} ,p_{j} ] = [ Q_{i} ,x_{j} ] = [ Q_{i} ,Q_{j} ] = [ p_{i} ,p_{j} ] = [ R_{i} ,p_{j} ] = 0`$.

```math
2
```

<div align="right"><a href="pdf/MIT8_321F17_Pset7.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/MIT8_321F17_Pset7.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that $`\vec{Q}`$ commutes with the Hamiltonian. Show that this has a classical analog by inspecting the classical equations of motion for the two particles (together with an identification of a classical quantity that corresponds to $`\vec{Q}`$).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>As $`[ \vec{Q} ,H ] = 0`$ and the two components of $`\vec{Q}`$ commute with each other, the Hamiltonian may be diagonalized simultaneously with $`\vec{Q}`$. For a fixed value of $`\vec{Q}`$, show that the Hamiltonian may be rewritten as

<a id="eq-6"></a>

```math
H = \frac{\left(\vec{Q} + q\vec{x} \times \vec{B}\right)^2}{4m} + \frac{\vec{p}^2}{m} + V(\vec{x}) \qquad \text{(6)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>The energy spectrum will depend on $`\vec{Q}`$ and can be determined exactly. To keep things simple specialize to $`\vec{Q} = 0`$, and find the exact spectrum.

```math
3
```

</div>

</div>


---

[← Problem Set 6](35-problem-set-6.md) · [Contents](00-contents.md) · [Problem Set 8 →](37-problem-set-8.md)
