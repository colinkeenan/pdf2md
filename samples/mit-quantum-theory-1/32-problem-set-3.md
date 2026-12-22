[← Problem Set 2](31-problem-set-2.md) · [Contents](00-contents.md) · [Problem Set 4 →](33-problem-set-4.md)

---

# Problem Set 3

<a id="00-front-matter"></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

## <a id="s-prob-set-3"></a>Prob Set 3

<a id="01-1-minimum-uncertainty-states-adapted-from-sakurai-1-18"></a>

## 1. Minimum uncertainty states (adapted from Sakurai 1.18)

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>The simplest way to derive the Schwarz inequality goes as follows. First observe

<a id="eq-1"></a>

```math
( \langle \alpha | + \lambda^{*} \langle \beta | ) \cdot ( | \alpha \rangle + \lambda | \beta \rangle ) \geq 0 \qquad \text{(1)}
```

for any complex number $`\lambda`$; then choose $`\lambda`$ in such a way that the preceding inequality reduces to the Schwarz inequality.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that the equality sign in the generalized uncertainty relation holds if the state in question satisfies

<a id="eq-2"></a>

```math
\Delta A | \alpha \rangle = \lambda \Delta B | \alpha \rangle \qquad \text{(2)}
```

with $`\lambda`$ purely _imaginary_.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Hence show that the Gaussian wave packet

<a id="eq-3"></a>

```math
\langle x^{\prime} | \alpha \rangle = \left( 2 \pi d^{2} \right)^{- 1 / 4} \exp \left( \frac{i \langle p \rangle x^{\prime}}{\hbar} - \frac{( x^{\prime} - \langle x \rangle )^{2}}{4 d^{2}} \right) \qquad \text{(3)}
```

satisfies the minimum uncertainty relation for $`x`$ and $`p`$.

</div>

<a id="02-2-the-uncertainty-relation-for-spin-sakurai-1-19-3-sakurai-1-22"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Pset3.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>

## 2. The uncertainty relation for spin (Sakurai 1.19) 3. Sakurai 1.22

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Pset3.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Pset3.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">4. </span>(a) For a particle in a state described by a real wave function show that the average momentum $`\langle p \rangle = 0`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Suppose the particle is in a general state with wave function $`\psi ( x )`$ with average momentum $`p_{0}`$. Show that the modified wave function $`e^{iPx/ \hbar} \psi ( x )`$ has average momentum $`p_{0} + P`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>A different perspective on the result above is obtained by considering the operator $`\tilde{T} ( P ) = e \tfrac{ixP}{\hbar}`$ where $`x`$ is the position operator and $`P`$ is real. Find $`\tilde{T} ( P ) p \tilde{T}^{\dagger} ( P )`$ and $`\tilde{T} ( P ) | p^{\prime} \rangle`$. Argue how the result of (b) follows from this calculation.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Consider $`\tilde{T} ( P )`$ together with the translation operator $`T ( a ) = e^{- \tfrac{ipa}{\hbar}}`$ defined in class. Is the product $`\tilde{T} ( P ) T ( a )`$ equal to $`e \tfrac{i ( Px - pa )}{\hbar}`$?

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">5. </span>Consider a spin-1$`/ 2`$ particle in the presence of a time independent magnetic field along the $`z`$-direction with the Hamiltonian

<a id="eq-6"></a>

```math
H = - \gamma BS_{z} \qquad \text{(6)}
```

($`\gamma`$ is a constant). At time $`t = 0`$ the spin state is an eigenstate of $`\vec{S} \cdot \hat{n}_{0}`$ where $`\hat{n}_{0}`$ lies in the $`xz`$ plane and makes an angle $`\theta`$ with the $`z`$ axis. Here you will consider the time evolution of this state.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>In the Schrodinger picture find the state at time $`t`$ in the $`S_{z}`$ basis. Hence find the probability that a measurement of $`S_{x}`$ at time $`t`$ will yield the value +$`\frac{\hbar}{2}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Recall that any state of a spin-1$`/ 2`$ system can be represented as a point $`\hat{n}`$ in the Bloch sphere. The evolution of the spin state in this problem can be described as a trajectory $`\hat{n} ( t )`$ on the Bloch sphere with $`\hat{n} ( t = 0 ) = \hat{n}_{0}`$. Show explicitly using the result above that $`\hat{n} ( t )`$ precesses about the $`z`$-axis at the Larmor frequency $`\gamma B`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Now using the Heisenberg picture derive the equation of motion for $`\langle \vec{S} \rangle`$. Re-derive the same equation within the Schrodinger picture using the calculation above.

```math
2
```

</div>

</div>


---

[← Problem Set 2](31-problem-set-2.md) · [Contents](00-contents.md) · [Problem Set 4 →](33-problem-set-4.md)
