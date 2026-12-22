[← Problem Set 9](38-problem-set-9.md) · [Contents](00-contents.md) · [Problem Set 11 →](40-problem-set-11.md)

---

# Problem Set 10

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Pset10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

## <a id="s-prob-set-10"></a>Prob Set 10

1. (a) Verify that the spin-1$`/ 2`$ operators

<a id="eq-1"></a>

```math
\vec{S} = \frac{\hbar \vec{\sigma}}{2} \qquad \text{(1)}
```

satisfy the spin commutation relations

<a id="eq-2"></a>

```math
[ S_{i} ,S_{j} ] = \hbar \epsilon_{ijk} S_{k} \qquad \text{(2)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Construct the operators for finite rotations about the three coordinate axes $`( x,y,x )`$ of a spin-1$`/ 2`$ system and write these as $`2 \times 2`$ matrices in the basis of eigenstates of $`S_{z}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Consider the eigenstate $`| + x \rangle`$ of $`S_{x}`$ with eigenvalue +$`\frac{\hbar}{2}`$. Construct a new state

<a id="eq-3"></a>

```math
| \psi \rangle = \mathcal{D}_{z} ( \phi ) | + x \rangle \qquad \text{(3)}
```

obtained by operating on this with a rotation about the $`z`$-axis by angle $`\phi`$. Show that this is an eigenstate of a spin operator $`\vec{S} \cdot \hat{n}`$ and find the unit vector $`\hat{n}`$.

</div>

2. Given an $`SU`$(2) matrix $`U`$ show that the quantitates

<a id="eq-4"></a>

```math
R_{ij} = \frac{1}{2} Tr \left( \sigma_{j} U^{\dagger} \sigma_{i} U \right) \qquad \text{(4)}
```

form the elements of an $`SO`$(3) rotation matrix.

This explicitly shows that $`( U, - U )`$ correspond to the same $`SO`$(3) matrix.

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Pset10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Pset10.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

3. (a) Use the result of Prob 4 in Problem Set 9 to study a finite rotation about, say the $`x`$ axis, by an angle $`\theta`$ in a spin-1 system. Show that

<a id="eq-5"></a>

<!-- pdf2md:fix \mathcal{D} ( R ( \theta ,x ˆ ) = 1 - i \sin \theta \frac{S_{x}}{\hbar} + ( \cos \theta - 1 ) \left( \frac{S_{x}}{\hbar} \right)^{2} \qquad \text{(5)} -->

```math
\mathcal{D} ( R ( \theta , \hat{x} ) = 1 - i \sin \theta \frac{S_{x}}{\hbar} + ( \cos \theta - 1 ) \left( \frac{S_{x}}{\hbar} \right)^{2} \qquad \text{(5)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The hat stands over the x. (The page itself does not close the first bracket.)

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>A spinless particle in a spherically symmetric potential is in a state with orbital angular momentum $`l = 1 ,m = 1`$. The state is rotated by an angle $`\theta`$ about the $`x`$ axis. What is the probability that a measurement of $`L_{z}`$ will yield the value $`m = 1`$? Repeat with a rotation by $`\theta`$ in the $`z`$ (instead of $`x`$) direction.

</div>

4. (a) Consider an electron in an atom in a state of orbital angular momentum $`l`$. Determine the allowed values of the total angular momentum $`J`$ of the electron obtained by adding the orbital and spin angular momenta.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find the Clebsch-Gordon coefficients describing the change from the basis $`| lm_{l} ,m_{s} \rangle`$ to the basis $`| J,m,l \rangle`$. Here $`m_{l} ,m_{s} ,m`$ are the eigenvalues of the orbital, spin, and total angular momenta along the $`z`$ axis.

</div>

5. **Sakurai 4.2**

```math
2
```


---

[← Problem Set 9](38-problem-set-9.md) · [Contents](00-contents.md) · [Problem Set 11 →](40-problem-set-11.md)
